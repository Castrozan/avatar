use avatar_conversation::talk::TalkFailure;
use avatar_conversation::talk::ports::exec::run_checked;
use avatar_conversation::talk::ports::{Readiness, Units};

use super::fake::Fake;

const SYSTEMCTL_TIMEOUT_SECONDS: f64 = 120.0;

fn systemctl(fake: &mut Fake, verb: &str, unit: &str) -> Result<(), TalkFailure> {
    let argv = ["systemctl", "--user", verb, unit];
    run_checked(fake, &argv, Some(SYSTEMCTL_TIMEOUT_SECONDS)).map(|_| ())
}

impl Units for Fake {
    fn unit_active(&mut self, unit: &str) -> bool {
        self.active.contains(unit)
    }

    fn bring_up(&mut self, _target: &str, _checks: &[Readiness]) -> Result<(), TalkFailure> {
        Ok(())
    }

    fn wait_until_ready(
        &mut self,
        _units: &[&str],
        _checks: &[Readiness],
    ) -> Result<(), TalkFailure> {
        Ok(())
    }

    fn remote_seat_listening(&mut self) -> bool {
        false
    }

    fn start(&mut self, unit: &str) -> Result<(), TalkFailure> {
        systemctl(self, "start", unit)
    }

    fn stop(&mut self, unit: &str) -> Result<(), TalkFailure> {
        systemctl(self, "stop", unit)
    }
}
