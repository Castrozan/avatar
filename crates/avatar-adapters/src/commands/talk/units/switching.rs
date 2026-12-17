use avatar_conversation::talk::TalkFailure;
use avatar_conversation::talk::ports::exec::run_checked;

use super::SystemdUnits;

const SWITCH_SECONDS: f64 = 120.0;

pub(super) fn switch(units: &mut SystemdUnits, verb: &str, unit: &str) -> Result<(), TalkFailure> {
    let argv = ["systemctl", "--user", verb, unit];
    run_checked(&mut units.process, &argv, Some(SWITCH_SECONDS)).map(|_| ())
}
