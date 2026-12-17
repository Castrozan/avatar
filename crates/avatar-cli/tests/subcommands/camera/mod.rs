use super::machine::{Machine, TestResult, text};

const ENCODER: (&str, &str) = ("ffmpeg", r#"echo started >> "${0%/*}/../log""#);

#[test]
fn a_camera_without_an_owned_browser_fails_before_any_encoder_starts() -> TestResult {
    let machine = Machine::with_tools(&[ENCODER])?;
    let output = machine.run(&["camera", "--fps", "30"])?;
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).starts_with("avatar: "));
    assert!(text(&output.stderr).contains("no endpoint"));
    assert_eq!(machine.logged(), "");
    Ok(())
}

#[cfg(target_os = "linux")]
mod owned_browser;
