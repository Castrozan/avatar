use std::io;
use std::time::Duration;

use tokio::signal::unix::{SignalKind, signal};

use super::room::Bridge;

const CHECK_INTERVAL: Duration = Duration::from_secs(5);
const ABSENCE_LIMIT: Duration = Duration::from_mins(1);

fn absence_after(absence: Duration, listener_present: bool) -> Duration {
    if listener_present {
        Duration::ZERO
    } else {
        absence + CHECK_INTERVAL
    }
}

async fn listener_gone(bridge: &Bridge) {
    let mut absence = Duration::ZERO;
    while absence < ABSENCE_LIMIT {
        tokio::time::sleep(CHECK_INTERVAL).await;
        absence = absence_after(absence, bridge.status().listener_present);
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

async fn dismissed(bridge: &Bridge) {
    tokio::select! {
        () = bridge.hung_up.notified() => {}
        _ = terminated() => {}
    }
}

pub(super) async fn ended(bridge: &Bridge) {
    tokio::select! {
        () = listener_gone(bridge) => {}
        () = dismissed(bridge) => {}
    }
}
