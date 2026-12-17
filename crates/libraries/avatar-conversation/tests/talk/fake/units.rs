use avatar_conversation::talk::TalkFailure;
use avatar_conversation::talk::ports::exec::run_checked;
use avatar_conversation::talk::ports::{Readiness, Units};
use serde_json::{Value, json};

use super::World;

const SYSTEMCTL_TIMEOUT_SECONDS: f64 = 120.0;

fn check_names(checks: &[Readiness]) -> Vec<&'static str> {
    checks.iter().map(|check| check.name()).collect()
}

fn systemctl(world: &mut World, verb: &str, unit: &str) -> Result<(), TalkFailure> {
    let argv = ["systemctl", "--user", verb, unit];
    run_checked(world, &argv, Some(SYSTEMCTL_TIMEOUT_SECONDS)).map(|_| ())
}

impl Units for World {
    fn unit_active(&mut self, unit: &str) -> bool {
        let series = self.scenario_field("units")[unit].clone();
        self.timeline(&series, &Value::Bool(false)) == Value::Bool(true)
    }

    fn bring_up(&mut self, target: &str, checks: &[Readiness]) -> Result<(), TalkFailure> {
        self.stamp(json!({"call": "bring_up", "target": target, "checks": check_names(checks)}));
        self.scripted("calls", "bring_up").map(|_| ())
    }

    fn wait_until_ready(
        &mut self,
        units: &[&str],
        checks: &[Readiness],
    ) -> Result<(), TalkFailure> {
        self.stamp(
            json!({"call": "wait_until_ready", "units": units, "checks": check_names(checks)}),
        );
        self.scripted("calls", "wait_until_ready").map(|_| ())
    }

    fn remote_seat_listening(&mut self) -> bool {
        let series = self.scenario_field("remote_seat_listening").clone();
        self.timeline(&series, &Value::Bool(false)) == Value::Bool(true)
    }

    fn start(&mut self, unit: &str) -> Result<(), TalkFailure> {
        systemctl(self, "start", unit)
    }

    fn stop(&mut self, unit: &str) -> Result<(), TalkFailure> {
        systemctl(self, "stop", unit)
    }
}
