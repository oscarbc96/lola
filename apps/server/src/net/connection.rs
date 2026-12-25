//! One connection: the greeting, and then whatever comes from either side.

use std::{collections::VecDeque, pin::Pin, sync::Arc, time::Duration};

use axum::extract::ws::{Message, WebSocket};
use domain::{DeviceId, Role, Timestamp};
use protocol::{
    ClientMessage, CommandOutcome, DeviceStatus, ErrorCode, PROTOCOL_VERSION, ServerMessage,
    is_accepted,
};
use tokio::{
    sync::{broadcast, oneshot, watch},
    time::{Instant, interval, sleep_until, timeout},
};

use super::{
    Core,
    hub::{AWAY, Cut, Stations, Ticket},
};
use crate::{
    Actor, Batch, Catchup,
    auth::{Entry, Refused, Who},
};

/// How long a device has to say who it is.
pub(super) const GREETING: Duration = Duration::from_secs(10);
const PING: Duration = Duration::from_secs(5);
/// How long a frame can take to leave.
const SEND: Duration = Duration::from_secs(10);
/// How long the other side has to close.
const GOODBYE: Duration = Duration::from_secs(2);

/// The connection is no longer of use.
struct Gone;

/// A device that is in.
struct Session {
    entry: Entry,
    /// Milliseconds to add to its times to get those of the server.
    clock_offset: i64,
    cut: oneshot::Receiver<Cut>,
    ticket: Ticket,
    /// The newer app there is to offer, if the device has an older one.
    update: Option<ServerMessage>,
}

pub(super) async fn serve(core: Arc<Core>, mut socket: WebSocket) {
    let session = match timeout(GREETING, greet(&core, &mut socket)).await {
        Ok(Ok(session)) => session,
        Ok(Err(Gone)) => return close(socket).await,
        Err(_) => return,
    };
    let Session {
        entry,
        clock_offset,
        cut,
        mut ticket,
        update,
    } = session;
    let device = entry.device;
    let cut = tokio::select! {
        cut = cut => cut.ok(),
        _ = pump(&core, &mut socket, entry, clock_offset, &mut ticket, update) => None,
    };
    // Before it shows as away, so that the time is there when it does.
    left(&core, device, ticket.heard.elapsed()).await;
    drop(ticket);
    if cut == Some(Cut::Unlinked) {
        tracing::info!(device = %device.0, "connection cut: unlinked");
        let _ = send(&mut socket, &error(ErrorCode::Unlinked)).await;
    }
    close(socket).await;
}

/// Keeps when a device left: not when the server noticed, but when it last gave
/// a sign of life.
async fn left(core: &Arc<Core>, device: DeviceId, silent: Duration) {
    let silent = i64::try_from(silent.as_millis()).unwrap_or(i64::MAX);
    let _ = blocking(core, move |core| {
        let at = Timestamp((core.clocks.wall)().0.saturating_sub(silent));
        if let Err(refused) = core.access.seen(device, at) {
            tracing::warn!("last seen not saved: {}", refused.code());
        }
    })
    .await;
}

/// Says goodbye and lets the last frames arrive.
async fn close(mut socket: WebSocket) {
    let _ = timeout(GOODBYE, async {
        if socket.send(Message::Close(None)).await.is_ok() {
            while let Some(Ok(_)) = socket.recv().await {}
        }
    })
    .await;
}

async fn greet(core: &Arc<Core>, socket: &mut WebSocket) -> Result<Session, Gone> {
    let (device_time, app_version) = match read(socket).await? {
        Some(ClientMessage::Hello {
            protocol,
            device_time,
            app_version,
        }) => {
            if !is_accepted(protocol, PROTOCOL_VERSION) {
                return refuse(socket, ErrorCode::UnsupportedVersion).await;
            }
            (device_time, app_version)
        }
        _ => return refuse(socket, ErrorCode::BadFrame).await,
    };
    let now = (core.clocks.wall)();
    let clock_offset = now.0.saturating_sub(device_time.0);
    let hello = ServerMessage::Hello {
        protocol: PROTOCOL_VERSION,
        server_version: env!("CARGO_PKG_VERSION").to_owned(),
        server_time: now,
    };
    send(socket, &hello).await?;

    let credential = match read(socket).await? {
        Some(ClientMessage::Authenticate { credential }) => credential,
        Some(_) => return refuse(socket, ErrorCode::NotAuthenticated).await,
        None => return refuse(socket, ErrorCode::BadFrame).await,
    };
    let entered = blocking(core, move |core| {
        let drift = clock_offset.saturating_neg();
        core.hub.enter(drift, || core.access.enter(&credential))
    })
    .await?;
    match entered {
        Ok((entry, ticket, cut)) => {
            let what = if entry.key.is_some() {
                "device linked"
            } else {
                "device connected"
            };
            tracing::info!(device = %entry.device.0, role = ?entry.role, "{what}");
            Ok(Session {
                entry,
                clock_offset,
                cut,
                ticket,
                update: update_for(core, &app_version),
            })
        }
        Err(refused) => {
            let code = refused.code();
            tracing::warn!("device refused: {code}");
            refuse(socket, code).await
        }
    }
}

/// The offer of the app served here, if it is newer than the device's.
fn update_for(core: &Core, app_version: &str) -> Option<ServerMessage> {
    let apk = crate::updates::latest_apk(core.apk_dir.as_deref()?)?;
    crate::updates::is_older(app_version, &apk.version).then(|| ServerMessage::UpdateOffered {
        url: format!("https://{}/v1/app.apk", core.address()),
        app_version: apk.version,
    })
}

/// Everything after the greeting, until the connection ends.
async fn pump(
    core: &Arc<Core>,
    socket: &mut WebSocket,
    entry: Entry,
    clock_offset: i64,
    ticket: &mut Ticket,
    update: Option<ServerMessage>,
) -> Result<(), Gone> {
    let Entry { device, role, key } = entry;
    let mut stations = core.hub.stations();
    send(socket, &ServerMessage::Authenticated { device, role, key }).await?;
    if let Some(update) = &update {
        send(socket, update).await?;
    }
    let mut shown = *stations.borrow_and_update();
    for message in presence(shown) {
        send(socket, &message).await?;
    }

    let mut feed = None;
    let mut ping = interval(PING);
    // A backup can be slow: the pings, the events and the commands go on. What
    // else is asked waits, as the answers go in the order of the requests.
    let mut backup: Option<Answer> = None;
    let mut waiting = VecDeque::new();
    loop {
        tokio::select! {
            frame = socket.recv() => {
                let frame = frame.and_then(Result::ok).ok_or(Gone)?;
                ticket.heard = Instant::now();
                let message = match frame {
                    Message::Text(text) => parse(&text),
                    Message::Binary(_) => None,
                    Message::Ping(_) | Message::Pong(_) => continue,
                    Message::Close(_) => return Err(Gone),
                };
                match message {
                    Some(ClientMessage::EventsFrom { seq, epoch }) => {
                        feed = Some(Feed::start(core, socket, seq, epoch).await?);
                    }
                    Some(message)
                        if backup.is_some()
                            && !matches!(message, ClientMessage::SendCommand { .. }) =>
                    {
                        waiting.push_back(message);
                    }
                    Some(message @ ClientMessage::BackupNow) => {
                        backup = Some(reply(core, device, clock_offset, message));
                    }
                    Some(message) => {
                        let answer = reply(core, device, clock_offset, message).await?;
                        send_text(socket, answer).await?;
                    }
                    None => send(socket, &error(ErrorCode::BadFrame)).await?,
                }
            }
            done = finished(&mut backup) => {
                backup = None;
                send_text(socket, done?).await?;
                while backup.is_none() && let Some(message) = waiting.pop_front() {
                    let slow = matches!(message, ClientMessage::BackupNow);
                    let answer = reply(core, device, clock_offset, message);
                    if slow {
                        backup = Some(answer);
                    } else {
                        send_text(socket, answer.await?).await?;
                    }
                }
            }
            batch = next(&mut feed) => {
                let last = feed.as_ref().map_or(0, |feed| feed.last);
                match batch {
                    Ok(batch) => {
                        let events: Vec<_> =
                            batch.iter().filter(|event| event.seq > last).cloned().collect();
                        if let (Some(feed), Some(newest)) = (&mut feed, events.last()) {
                            feed.last = newest.seq;
                            send(socket, &ServerMessage::Events { events }).await?;
                        }
                    }
                    // Too slow to follow: it starts again from what it has.
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        feed = Some(Feed::start(core, socket, Some(last), None).await?);
                    }
                    Err(broadcast::error::RecvError::Closed) => return Err(Gone),
                }
            }
            changed = stations.changed() => {
                changed.map_err(|_| Gone)?;
                shown = tell_changes(socket, &mut stations, shown).await?;
            }
            _ = ping.tick() => {
                send_message(socket, Message::Ping(Vec::new().into())).await?;
            }
            // It does not even answer the pings: nobody is there.
            () = sleep_until(ticket.heard + AWAY) => return Err(Gone),
        }
    }
}

/// An answer on its way.
type Answer = Pin<Box<dyn Future<Output = Result<String, Gone>> + Send>>;

fn reply(core: &Arc<Core>, device: DeviceId, clock_offset: i64, message: ClientMessage) -> Answer {
    let core = Arc::clone(core);
    Box::pin(async move {
        blocking(&core, move |core| {
            text(&answer(core, device, clock_offset, message))
        })
        .await
    })
}

/// The answer once it is there, or never if there is none on its way.
async fn finished(answer: &mut Option<Answer>) -> Result<String, Gone> {
    match answer {
        Some(answer) => answer.await,
        None => std::future::pending().await,
    }
}

/// The events a device follows.
struct Feed {
    batches: broadcast::Receiver<Batch>,
    /// The last event it was sent.
    last: u64,
}

impl Feed {
    /// Sends what is missing after `seq`. It listens before looking, so nothing
    /// is lost in between; what comes twice is skipped later.
    async fn start(
        core: &Arc<Core>,
        socket: &mut WebSocket,
        seq: Option<u64>,
        epoch: Option<String>,
    ) -> Result<Self, Gone> {
        let batches = core.engine.subscribe();
        let (last, frame) = blocking(core, move |core| {
            // Events of another history are no use: it takes everything.
            let other = epoch.is_some_and(|epoch| epoch != core.engine.epoch());
            let missing = match seq {
                Some(seq) if !other => core.engine.events_since(seq),
                _ => core.engine.snapshot(),
            };
            match missing {
                Catchup::Events(events) => {
                    let last = events.last().map(|event| event.seq).or(seq);
                    (last.unwrap_or(0), text(&ServerMessage::Events { events }))
                }
                Catchup::Snapshot { seq, state } => {
                    let state = Box::new(Arc::unwrap_or_clone(state));
                    let epoch = core.engine.epoch().to_owned();
                    (seq, text(&ServerMessage::Snapshot { seq, epoch, state }))
                }
            }
        })
        .await?;
        send_text(socket, frame).await?;
        Ok(Self { batches, last })
    }
}

/// The next events, or never if the device has not asked for them.
async fn next(feed: &mut Option<Feed>) -> Result<Batch, broadcast::error::RecvError> {
    match feed {
        Some(feed) => feed.batches.recv().await,
        None => std::future::pending().await,
    }
}

fn presence(stations: Stations) -> [ServerMessage; 2] {
    use domain::Station::{Bar, Kitchen};

    [(Kitchen, stations.kitchen), (Bar, stations.bar)]
        .map(|(station, connected)| ServerMessage::StationPresence { station, connected })
}

async fn tell_changes(
    socket: &mut WebSocket,
    stations: &mut watch::Receiver<Stations>,
    shown: Stations,
) -> Result<Stations, Gone> {
    let current = *stations.borrow_and_update();
    for (before, now) in presence(shown).into_iter().zip(presence(current)) {
        if before != now {
            send(socket, &now).await?;
        }
    }
    Ok(current)
}

/// What a device that is in is answered. Blocks: it writes to the disk and
/// checks PINs.
fn answer(
    core: &Core,
    device: DeviceId,
    clock_offset: i64,
    message: ClientMessage,
) -> ServerMessage {
    if let ClientMessage::SendCommand { command } = message {
        let access = core
            .access
            .check(device, command.staff, &core.engine.state())
            .map_err(|refused| refused.code());
        let id = command.id;
        let actor = Actor {
            device,
            clock_offset,
            access,
        };
        let outcome: CommandOutcome = core.engine.submit(actor, command);
        return ServerMessage::CommandResult { id, outcome };
    }
    try_answer(core, device, message).unwrap_or_else(|refused| error(refused.code()))
}

fn try_answer(
    core: &Core,
    device: DeviceId,
    message: ClientMessage,
) -> Result<ServerMessage, Refused> {
    let Core { access, hub, .. } = core;
    match message {
        ClientMessage::StartShift { staff, pin } => {
            access.start_shift(device, staff, &pin, &core.engine.state())?;
            return Ok(ServerMessage::ShiftStarted { staff });
        }
        ClientMessage::ChangeRole { role, pin } => {
            if role == Role::Admin {
                access.check_pin(device, Who::Admin, pin.as_ref())?;
            }
            hub.change_role(device, role, || access.set_role(device, role))?;
            tracing::info!(device = %device.0, ?role, "role changed");
            return Ok(ServerMessage::RoleChanged { role });
        }
        ClientMessage::SetAdminPin { pin } => {
            access.check_admin(device)?;
            access.set_pin(Who::Admin, &pin)?;
        }
        ClientMessage::SetStaffPin { staff, pin } => {
            access.check_admin(device)?;
            // The waiter comes first.
            if !core.engine.state().staff.contains_key(&staff) {
                return Err(ErrorCode::BadFrame.into());
            }
            access.set_pin(Who::Staff(staff), &pin)?;
        }
        ClientMessage::CreatePairing { role } => {
            access.check_admin(device)?;
            let (pairing, expires_at) =
                access.create_pairing(role, core.address(), core.fingerprint.clone())?;
            return Ok(ServerMessage::PairingCreated {
                pairing,
                expires_at,
            });
        }
        ClientMessage::ListDevices => {
            access.check_admin(device)?;
            let devices = access.devices()?.into_iter().map(|linked| {
                let (connected, clock_drift) = hub.status(linked.device);
                DeviceStatus {
                    device: linked.device,
                    name: linked.name,
                    role: linked.role,
                    connected,
                    clock_drift,
                    last_seen: linked.last_seen,
                }
            });
            return Ok(ServerMessage::Devices {
                devices: devices.collect(),
                wifi: access.wifi_name()?,
            });
        }
        ClientMessage::UnlinkDevice { device: other } => {
            access.check_admin(device)?;
            hub.unlink(other, || access.unlink(other))?;
            tracing::info!(device = %other.0, "device unlinked");
        }
        ClientMessage::SetWifi { name, password } => {
            access.check_admin(device)?;
            access.set_wifi(&name, password.as_ref())?;
        }
        ClientMessage::BackupStatus => {
            access.check_admin(device)?;
            return Ok(backup_status(core));
        }
        ClientMessage::BackupNow => {
            access.check_admin(device)?;
            // A failure is in the status the admin gets.
            let _ = core.backups.run((core.clocks.wall)());
            return Ok(backup_status(core));
        }
        // Out of turn. The other two are answered before getting here.
        ClientMessage::Hello { .. }
        | ClientMessage::Authenticate { .. }
        | ClientMessage::EventsFrom { .. }
        | ClientMessage::SendCommand { .. } => return Err(ErrorCode::BadFrame.into()),
    }
    Ok(ServerMessage::Done)
}

fn backup_status(core: &Core) -> ServerMessage {
    let status = core.backups.status();
    ServerMessage::BackupStatus {
        last_ok: status.last_ok,
        failed_at: status.failed_at,
    }
}

/// Runs what blocks away from the threads of the network.
async fn blocking<T: Send + 'static>(
    core: &Arc<Core>,
    run: impl FnOnce(&Core) -> T + Send + 'static,
) -> Result<T, Gone> {
    let core = Arc::clone(core);
    // It fails only if it panics: the connection ends and the device tries again.
    tokio::task::spawn_blocking(move || run(&core))
        .await
        .map_err(|_| Gone)
}

/// The next frame of the greeting. `None` if it cannot be read.
async fn read(socket: &mut WebSocket) -> Result<Option<ClientMessage>, Gone> {
    loop {
        match socket.recv().await {
            Some(Ok(Message::Text(text))) => return Ok(parse(&text)),
            Some(Ok(Message::Binary(_))) => return Ok(None),
            Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
            Some(Ok(Message::Close(_)) | Err(_)) | None => return Err(Gone),
        }
    }
}

fn parse(text: &str) -> Option<ClientMessage> {
    let message = serde_json::from_str(text).ok();
    if message.is_none() {
        // Not why: the error repeats what it could not read, maybe a PIN.
        tracing::warn!("unreadable frame");
    }
    message
}

fn error(code: ErrorCode) -> ServerMessage {
    ServerMessage::Error { code }
}

/// Tells why and ends the connection.
async fn refuse<T>(socket: &mut WebSocket, code: ErrorCode) -> Result<T, Gone> {
    send(socket, &error(code)).await?;
    Err(Gone)
}

fn text(message: &ServerMessage) -> String {
    serde_json::to_string(message).expect("the frames always serialize")
}

async fn send(socket: &mut WebSocket, message: &ServerMessage) -> Result<(), Gone> {
    send_text(socket, text(message)).await
}

async fn send_text(socket: &mut WebSocket, text: String) -> Result<(), Gone> {
    send_message(socket, Message::text(text)).await
}

async fn send_message(socket: &mut WebSocket, message: Message) -> Result<(), Gone> {
    match timeout(SEND, socket.send(message)).await {
        Ok(Ok(())) => Ok(()),
        _ => Err(Gone),
    }
}
