use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use super::join::Starting;

const BRIDGE_SERVICE: &str = "avatar-discord-voice.service";

pub struct SystemBridge {
    began: Instant,
}

impl Default for SystemBridge {
    fn default() -> Self {
        Self {
            began: Instant::now(),
        }
    }
}

impl Starting for SystemBridge {
    fn start_the_bridge(&mut self) {
        let mut systemctl = Command::new("systemctl");
        systemctl.args(["--user", "start", "--no-block", BRIDGE_SERVICE]);
        drop(
            systemctl
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status(),
        );
    }

    fn monotonic(&mut self) -> f64 {
        self.began.elapsed().as_secs_f64()
    }

    fn sleep(&mut self, seconds: f64) {
        thread::sleep(Duration::from_secs_f64(seconds));
    }
}
