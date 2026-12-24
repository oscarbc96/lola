//! Who is connected now.

use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use domain::{DeviceId, Role, Station};
use tokio::{
    sync::{oneshot, watch},
    time::Instant,
};

use crate::{
    Clocks,
    auth::{Entry, Refused, lock, station},
};

/// How long a station can be away before anyone is told.
pub(super) const AWAY: Duration = Duration::from_secs(15);

/// Milliseconds a clock can be wrong before administration is told.
const MAX_DRIFT: u64 = 2 * 60 * 1_000;

/// Why the server ends a connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Cut {
    /// The device opened another one.
    Replaced,
    Unlinked,
}

/// The stations with someone at them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Stations {
    pub kitchen: bool,
    pub bar: bool,
}

struct Peer {
    role: Role,
    /// Milliseconds its clock is ahead.
    drift: i64,
    link: Link,
}

enum Link {
    Open {
        number: u64,
        cut: oneshot::Sender<Cut>,
    },
    LeftAt(Duration),
}

#[derive(Default)]
struct Peers {
    all: BTreeMap<DeviceId, Peer>,
    /// The number of the last connection.
    last: u64,
}

pub(super) struct Hub {
    peers: Mutex<Peers>,
    stations: watch::Sender<Stations>,
    clocks: Clocks,
}

/// A connection. Dropping it is leaving, however it ends.
pub(super) struct Ticket {
    hub: Arc<Hub>,
    device: DeviceId,
    number: u64,
    /// When the device last gave a sign of life.
    pub heard: Instant,
}

impl Drop for Ticket {
    fn drop(&mut self) {
        // Away since then, not since the server noticed.
        let left_at = (self.hub.clocks.steady)().saturating_sub(self.heard.elapsed());
        let mut peers = lock(&self.hub.peers);
        if let Some(peer) = peers.all.get_mut(&self.device)
            && matches!(peer.link, Link::Open { number, .. } if number == self.number)
        {
            peer.link = Link::LeftAt(left_at);
        }
    }
}

impl Hub {
    pub fn new(clocks: Clocks) -> Self {
        Self {
            peers: Mutex::default(),
            stations: watch::Sender::default(),
            clocks,
        }
    }

    /// Lets a device in and ends its other connection, if any. The check runs
    /// under the lock, so that nobody is unlinked between it and getting in.
    pub fn enter(
        self: &Arc<Self>,
        drift: i64,
        check: impl FnOnce() -> Result<Entry, Refused>,
    ) -> Result<(Entry, Ticket, oneshot::Receiver<Cut>), Refused> {
        let mut peers = lock(&self.peers);
        let entry = check()?;
        peers.last += 1;
        let number = peers.last;
        let (cut, is_cut) = oneshot::channel();
        let peer = Peer {
            role: entry.role,
            drift,
            link: Link::Open { number, cut },
        };
        if let Some(old) = peers.all.insert(entry.device, peer) {
            old.end(Cut::Replaced);
        }
        self.tell(&mut peers);
        let ticket = Ticket {
            hub: Arc::clone(self),
            device: entry.device,
            number,
            heard: Instant::now(),
        };
        Ok((entry, ticket, is_cut))
    }

    pub fn change_role(
        &self,
        device: DeviceId,
        role: Role,
        save: impl FnOnce() -> Result<(), Refused>,
    ) -> Result<(), Refused> {
        let mut peers = lock(&self.peers);
        save()?;
        if let Some(peer) = peers.all.get_mut(&device) {
            peer.role = role;
        }
        self.tell(&mut peers);
        Ok(())
    }

    /// Ends the connection of a device as soon as `save` is done.
    pub fn unlink(
        &self,
        device: DeviceId,
        save: impl FnOnce() -> Result<(), Refused>,
    ) -> Result<(), Refused> {
        let mut peers = lock(&self.peers);
        save()?;
        if let Some(peer) = peers.all.remove(&device) {
            peer.end(Cut::Unlinked);
        }
        self.tell(&mut peers);
        Ok(())
    }

    /// Whether a device is connected, and how wrong its clock is if it is worth
    /// telling.
    pub fn status(&self, device: DeviceId) -> (bool, Option<i64>) {
        let peers = lock(&self.peers);
        let peer = peers.all.get(&device);
        match peer.filter(|peer| matches!(peer.link, Link::Open { .. })) {
            Some(peer) => {
                let is_wrong = peer.drift.unsigned_abs() > MAX_DRIFT;
                (true, is_wrong.then_some(peer.drift))
            }
            None => (false, None),
        }
    }

    pub fn stations(&self) -> watch::Receiver<Stations> {
        self.stations.subscribe()
    }

    /// Looks for stations that have been away for too long.
    pub fn refresh(&self) {
        self.tell(&mut lock(&self.peers));
    }

    fn tell(&self, peers: &mut Peers) {
        let now = (self.clocks.steady)();
        peers.all.retain(|_, peer| match peer.link {
            Link::Open { .. } => true,
            Link::LeftAt(at) => now.saturating_sub(at) < AWAY,
        });
        let is_there = |which| (peers.all.values()).any(|peer| station(peer.role) == Some(which));
        let stations = Stations {
            kitchen: is_there(Station::Kitchen),
            bar: is_there(Station::Bar),
        };
        self.stations.send_if_modified(|known| {
            let is_new = *known != stations;
            *known = stations;
            is_new
        });
    }
}

impl Peer {
    fn end(self, why: Cut) {
        if let Link::Open { cut, .. } = self.link {
            // It may be leaving by itself.
            let _ = cut.send(why);
        }
    }
}
