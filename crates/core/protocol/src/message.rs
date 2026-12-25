//! The frames. A connection goes: hello both ways, authenticate, start a shift
//! (waiters), ask for the events, then commands and whatever the server pushes.

use domain::{
    ArticleId, CommandEnvelope, CommandId, DeviceId, Event, Rejection, Role, StaffId, State,
    Station, Timestamp,
};
use serde::{Deserialize, Serialize};

use crate::{ErrorCode, PairingCode, Secret};

pub const PROTOCOL_VERSION: u16 = 1;

/// Whether a server speaking `server` talks to an app speaking `client`: the
/// current version and the previous one.
pub const fn is_accepted(client: u16, server: u16) -> bool {
    client <= server && server - client <= 1
}

/// From the app to the server.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    /// The first frame of every connection.
    Hello {
        protocol: u16,
        app_version: String,
        /// The clock of the device now: the server corrects the times of its
        /// commands by the difference with its own.
        device_time: Timestamp,
    },
    Authenticate {
        credential: Credential,
    },
    /// A waiter identifies with the PIN.
    StartShift {
        staff: StaffId,
        pin: Secret,
    },
    SendCommand {
        command: CommandEnvelope,
    },
    /// Everything after `seq`; `None`, or too far behind, gets a snapshot. New
    /// events keep coming afterwards.
    ///
    /// `epoch` is the one of the snapshot the device has. Another one means the
    /// server went back to a backup: the device gets a snapshot whatever `seq`.
    EventsFrom {
        seq: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        epoch: Option<String>,
    },
    /// Uses the device for something else. Only administration asks for its PIN.
    ChangeRole {
        role: Role,
        pin: Option<Secret>,
    },
    // From here on, only with an administration session.
    SetAdminPin {
        pin: Secret,
    },
    SetStaffPin {
        staff: StaffId,
        pin: Secret,
    },
    /// A QR to link another device with this role.
    CreatePairing {
        role: Role,
    },
    ListDevices,
    /// Its key stops working and its connection is cut at once.
    UnlinkDevice {
        device: DeviceId,
    },
    /// The wifi that goes in the pairing QR. Without a password the stored one
    /// stays; an open network has an empty one.
    SetWifi {
        name: String,
        #[serde(default)]
        password: Option<Secret>,
    },
    /// When the last backup worked, and whether the latest one failed.
    BackupStatus,
    /// Makes a backup now and answers with [`ServerMessage::BackupStatus`].
    BackupNow,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Credential {
    /// The one-use code of the pairing QR: links a new device.
    Pairing {
        code: Secret,
        /// What the device is called in administration.
        name: String,
    },
    /// The key the device got when it was linked.
    Key { device: DeviceId, key: Secret },
}

/// From the server to the app.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    Hello {
        protocol: u16,
        server_version: String,
        server_time: Timestamp,
    },
    Authenticated {
        device: DeviceId,
        role: Role,
        /// Only after pairing: the key to keep for the next times.
        key: Option<Secret>,
    },
    ShiftStarted {
        staff: StaffId,
    },
    CommandResult {
        id: CommandId,
        outcome: CommandOutcome,
    },
    /// In order and without gaps.
    Events {
        events: Vec<NumberedEvent>,
    },
    /// Everything, as it is after event `seq`.
    Snapshot {
        seq: u64,
        /// Changes when the server goes back to a backup.
        epoch: String,
        state: Box<State>,
    },
    StationPresence {
        station: Station,
        connected: bool,
    },
    /// What is left of an article: `None` is no limit, zero is sold out.
    SoldOut {
        article: ArticleId,
        left: Option<u32>,
    },
    /// The server has a newer app, served over the local network.
    UpdateOffered {
        app_version: String,
        url: String,
    },
    RoleChanged {
        role: Role,
    },
    /// `failed_at` is set while the latest backup failed: administration shows
    /// a warning until one works.
    BackupStatus {
        last_ok: Option<Timestamp>,
        failed_at: Option<Timestamp>,
    },
    /// What administration asked for is saved.
    Done,
    PairingCreated {
        pairing: PairingCode,
        expires_at: Timestamp,
    },
    Devices {
        devices: Vec<DeviceStatus>,
        /// The name of the saved wifi network, never its password.
        #[serde(default)]
        wifi: Option<String>,
    },
    Error {
        code: ErrorCode,
    },
}

/// A linked device, as administration sees it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceStatus {
    pub device: DeviceId,
    pub name: String,
    pub role: Role,
    pub connected: bool,
    /// Milliseconds its clock is ahead of the server, or behind if negative.
    /// Only when it is wrong enough to tell someone.
    pub clock_drift: Option<i64>,
    /// When it last came in or left. Unknown for one not seen since this is
    /// kept.
    #[serde(default)]
    pub last_seen: Option<Timestamp>,
}

/// What happened to a command. The server answers the same if it comes twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CommandOutcome {
    /// Saved. `seq` is the last event after it.
    Accepted { seq: u64 },
    /// The rules say no.
    Rejected { rejection: Rejection },
    /// The server refused or could not save it.
    Failed { error: ErrorCode },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NumberedEvent {
    pub seq: u64,
    pub event: Event,
}
