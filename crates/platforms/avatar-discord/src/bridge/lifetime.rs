use std::io;
use std::time::Duration;

use tokio::signal::unix::{SignalKind, signal};

use super::hub::Hub;
use super::room::Bridge;

const CHECK_INTERVAL: Duration = Duration::from_secs(5);
const ABSENCE_LIMIT: Duration = Duration::from_mins(1);
const VACANCY_INTERVAL: Duration = Duration::from_secs(2);
const VACANCY_CHECKS: u32 = 2;

fn absence_after(absence: Duration, staying: bool) -> Duration {
    if staying {
        Duration::ZERO
    } else {
        absence + CHECK_INTERVAL
    }
}

pub(super) async fn stay_over(bridge: &Bridge) {
    let mut absence = Duration::ZERO;
    while absence < ABSENCE_LIMIT {
        tokio::time::sleep(CHECK_INTERVAL).await;
        absence = absence_after(absence, bridge.staying());
    }
}

async fn terminated() -> io::Result<()> {
    let mut terminate = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    tokio::select! {
        _ = terminate.recv() => Ok(()),
        _ = interrupt.recv() => Ok(()),
    }
}

async fn vacated(hub: &Hub) {
    let mut vacant = 0;
    while vacant < VACANCY_CHECKS {
        tokio::time::sleep(VACANCY_INTERVAL).await;
        vacant = if hub.vacant() { vacant + 1 } else { 0 };
    }
}

pub(super) async fn ended(hub: &Hub) {
    tokio::select! {
        () = vacated(hub) => {}
        _ = terminated() => {}
    }
}
