//! Who may do what.

use domain::{Command, DeviceId, Role, State};

/// Whether a device with this role may send the command.
pub fn allows(_role: Role, _device: DeviceId, _command: &Command, _state: &State) -> bool {
    false
}
