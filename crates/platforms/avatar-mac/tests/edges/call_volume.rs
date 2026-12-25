use std::fs;

use avatar_mac::meeting::CallDefaults;

use crate::fakes::TestResult;
use crate::process::room_fixtures::room;

#[test]
fn the_call_devices_are_opened_fully_once_they_are_the_defaults() -> TestResult {
    let directory = tempfile::tempdir()?;
    room(directory.path())?.route_defaults_to_the_call()?;
    let opened = fs::read_to_string(directory.path().join("opened-device"))?;
    let volume = fs::read_to_string(directory.path().join("volume"))?;
    assert_eq!(opened, "BlackHole16ch_UID");
    assert_eq!(volume, "set volume output volume 100 input volume 100");
    Ok(())
}

#[test]
fn the_real_speakers_that_play_system_sounds_keep_their_volume() -> TestResult {
    let directory = tempfile::tempdir()?;
    room(directory.path())?.route_defaults_to_the_call()?;
    let opened = fs::read_to_string(directory.path().join("opened-system-device"))?;
    let after = fs::read_to_string(directory.path().join("default-system"))?;
    assert_eq!(opened, "BlackHole16ch_UID");
    assert_eq!(after, "headset-system");
    Ok(())
}
