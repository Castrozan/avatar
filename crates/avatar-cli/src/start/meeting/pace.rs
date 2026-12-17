use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use avatar_seat::meetings::recording::ports::Pace;
use tokio::runtime::Builder;
use tokio::signal::unix::{Signal, SignalKind, signal};

const SLICE: Duration = Duration::from_millis(100);

pub(super) struct SystemPace {
    stop_requested: Arc<AtomicBool>,
}

impl SystemPace {
    pub(super) fn stopping_on_signals() -> io::Result<Self> {
        let stop_requested = Arc::new(AtomicBool::new(false));
        watch_signals(Arc::clone(&stop_requested))?;
        Ok(Self { stop_requested })
    }
}

impl Pace for SystemPace {
    fn now(&mut self) -> f64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0.0, |elapsed| elapsed.as_secs_f64())
    }

    fn wait(&mut self, seconds: f64) -> bool {
        wait_unless_stopped(seconds, &self.stop_requested)
    }
}

fn watch_signals(stop_requested: Arc<AtomicBool>) -> io::Result<()> {
    let runtime = Builder::new_current_thread().enable_all().build()?;
    let entered = runtime.enter();
    let interrupt = signal(SignalKind::interrupt())?;
    let terminate = signal(SignalKind::terminate())?;
    drop(entered);
    thread::spawn(move || runtime.block_on(until_signalled(interrupt, terminate, stop_requested)));
    Ok(())
}

async fn until_signalled(mut interrupt: Signal, mut terminate: Signal, flag: Arc<AtomicBool>) {
    tokio::select! {
        _ = interrupt.recv() => {}
        _ = terminate.recv() => {}
    }
    flag.store(true, Ordering::SeqCst);
}

fn wait_unless_stopped(seconds: f64, flag: &AtomicBool) -> bool {
    let deadline = Instant::now() + Duration::from_secs_f64(seconds.max(0.0));
    while !flag.load(Ordering::SeqCst) && Instant::now() < deadline {
        thread::sleep(SLICE.min(deadline.saturating_duration_since(Instant::now())));
    }
    !flag.load(Ordering::SeqCst)
}
