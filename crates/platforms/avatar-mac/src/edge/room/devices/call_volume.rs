use std::path::Path;
use std::time::Duration;

use crate::edge::stage::run_capturing;
use crate::failure::Failure;

const VOLUME_TIMEOUT: Duration = Duration::from_secs(10);
const FULL_VOLUME: [&str; 2] = ["-e", "set volume output volume 100 input volume 100"];

pub(super) fn open_default_devices_fully(volume_setter: &Path) -> Result<(), Failure> {
    let arguments = FULL_VOLUME.map(str::to_owned);
    run_capturing(volume_setter, &arguments, VOLUME_TIMEOUT).map(drop)
}
