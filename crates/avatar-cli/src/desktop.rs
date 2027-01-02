use std::io;
use std::process::ExitCode;

use clap::{Args, Subcommand};

use crate::support::configuration::Configuration;

const DEFAULT_HEIGHT: f64 = 560.0;

#[derive(Args)]
pub(crate) struct DesktopOptions {
    #[command(subcommand)]
    action: DesktopAction,
}

#[derive(Subcommand)]
enum DesktopAction {
    #[command(about = "Stand the whole character on the desktop; hold Option to drag it")]
    On {
        #[arg(long, default_value_t = DEFAULT_HEIGHT, value_parser = height)]
        height: f64,
    },
    #[command(about = "Take the character off the desktop")]
    Off,
    #[command(hide = true)]
    Stand {
        #[arg(long)]
        height: f64,
    },
}

fn height(text: &str) -> Result<f64, String> {
    match text.parse::<f64>() {
        Ok(height) if (150.0..=3000.0).contains(&height) => Ok(height),
        _ => Err("a height is 150 to 3000 points".to_owned()),
    }
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn run(_: &DesktopOptions, _: &Configuration) -> io::Result<ExitCode> {
    Err(io::Error::other(
        "the desktop character stands on a Mac only; avatar show opens the window here",
    ))
}

#[cfg(target_os = "macos")]
pub(crate) fn run(options: &DesktopOptions, configuration: &Configuration) -> io::Result<ExitCode> {
    match options.action {
        DesktopAction::On { height } => mac::on(height, configuration)?,
        DesktopAction::Off => {
            mac::off()?;
            crate::stage::leave_stage(configuration)?;
        }
        DesktopAction::Stand { height } => mac::stand(height, configuration)?,
    }
    Ok(ExitCode::SUCCESS)
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn is_standing() -> io::Result<bool> {
    Ok(false)
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn step_off() -> io::Result<()> {
    Ok(())
}

#[cfg(target_os = "macos")]
pub(crate) use mac::{is_standing, off as step_off};

#[cfg(target_os = "macos")]
mod mac {
    use std::fs;
    use std::io::{self, Write};
    use std::os::unix::process::CommandExt;
    use std::path::PathBuf;
    use std::process::{Command, Stdio};

    use avatar_desktop::Standing;
    use nix::errno::Errno;
    use nix::fcntl::{Flock, FlockArg};
    use nix::sys::signal::{Signal, kill};
    use nix::unistd::Pid;

    use crate::stage::bring_on;
    use crate::support::configuration::Configuration;
    use crate::support::runtime::session_directory;

    const LOCK_FILE: &str = "desktop.lock";
    const WIDTH_SHARE: f64 = 0.72;

    fn lock_path() -> PathBuf {
        session_directory().join(LOCK_FILE)
    }

    fn lock() -> io::Result<Option<Flock<fs::File>>> {
        fs::create_dir_all(session_directory())?;
        let file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock_path())?;
        match Flock::lock(file, FlockArg::LockExclusiveNonblock) {
            Ok(held) => Ok(Some(held)),
            Err((_, Errno::EWOULDBLOCK)) => Ok(None),
            Err((_, error)) => Err(error.into()),
        }
    }

    pub(crate) fn is_standing() -> io::Result<bool> {
        Ok(lock()?.is_none())
    }

    pub(super) fn on(height: f64, configuration: &Configuration) -> io::Result<()> {
        bring_on(configuration)?;
        off()?;
        Command::new(std::env::current_exe()?)
            .args(["desktop", "stand", "--height", &height.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()?;
        Ok(())
    }

    pub(crate) fn off() -> io::Result<()> {
        if lock()?.is_some() {
            return Ok(());
        }
        let text = fs::read_to_string(lock_path())?;
        let pid: i32 = text.trim().parse().map_err(io::Error::other)?;
        kill(Pid::from_raw(pid), Signal::SIGTERM)?;
        lock_after_the_last_one().map(drop)
    }

    fn lock_after_the_last_one() -> io::Result<Flock<fs::File>> {
        for _ in 0..40 {
            if let Some(held) = lock()? {
                return Ok(held);
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        Err(io::Error::other("a character already stands on the desktop"))
    }

    pub(super) fn stand(height: f64, configuration: &Configuration) -> io::Result<()> {
        let mut held = lock_after_the_last_one()?;
        held.set_len(0)?;
        write!(held, "{}", std::process::id())?;
        held.flush()?;
        avatar_desktop::stand(&Standing {
            url: format!(
                "http://127.0.0.1:{}/?viewer&desktop",
                configuration.ports.renderer
            ),
            width: height * WIDTH_SHARE,
            height,
        })
    }
}
