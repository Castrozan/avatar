use std::ffi::OsString;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

const LIBRARY: &str = "avatar_blood";
const MAC_TARGET: &str = "MACOSX_DEPLOYMENT_TARGET";
const OLDEST_MAC_RUST_SUPPORTS: &str = "11.0";

fn build_directory() -> io::Result<PathBuf> {
    std::env::var_os("OUT_DIR")
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::other("cargo did not name OUT_DIR"))
}

fn mac_target() -> OsString {
    std::env::var_os(MAC_TARGET).unwrap_or_else(|| OLDEST_MAC_RUST_SUPPORTS.into())
}

fn compiler(directory: &Path) -> Command {
    let mut command = Command::new("blood");
    command
        .current_dir("blood")
        .env("BLOOD_CPU", "generic")
        .env(MAC_TARGET, mac_target())
        .arg("--db")
        .arg(directory.join("store"));
    command
}

fn compile(directory: &Path) -> io::Result<()> {
    let status = compiler(directory)
        .args(["build", LIBRARY, "--emit", "staticlib"])
        .args(["--rt-prefix", LIBRARY, "-o"])
        .arg(directory.join(format!("lib{LIBRARY}.a")))
        .status()
        .map_err(|error| io::Error::other(format!("the Blood compiler did not start: {error}")))?;
    let failure = || io::Error::other(format!("the Blood compiler: {status}"));
    status.success().then_some(()).ok_or_else(failure)
}

fn instructions(directory: &Path) -> [String; 6] {
    [
        "rerun-if-changed=blood".to_owned(),
        "rerun-if-env-changed=PATH".to_owned(),
        "rerun-if-env-changed=BLOOD_CC".to_owned(),
        format!("rerun-if-env-changed={MAC_TARGET}"),
        format!("rustc-link-search=native={}", directory.display()),
        format!("rustc-link-lib=static={LIBRARY}"),
    ]
}

fn main() -> io::Result<()> {
    let directory = build_directory()?;
    compile(&directory)?;
    instructions(&directory)
        .iter()
        .try_for_each(|instruction| writeln!(io::stdout(), "cargo::{instruction}"))
}
