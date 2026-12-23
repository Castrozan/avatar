use std::error::Error;
use std::process::Command;

use super::install;

type TestResult = Result<(), Box<dyn Error>>;

#[test]
fn a_fake_program_runs_its_body_with_its_own_name_arguments_and_exit_code() -> TestResult {
    let directory = tempfile::tempdir()?;
    let program = directory.path().join("tool");
    install(&program, "printf '%s|' \"$0\" \"$@\"; exit 7")?;
    let output = Command::new(&program).args(["one two", "three"]).output()?;
    let expected = format!("{}|one two|three|", program.display());
    assert_eq!(String::from_utf8(output.stdout)?, expected);
    assert_eq!(output.status.code(), Some(7));
    Ok(())
}

#[test]
fn installing_again_replaces_the_body() -> TestResult {
    let directory = tempfile::tempdir()?;
    let program = directory.path().join("tool");
    install(&program, "echo first")?;
    install(&program, "echo second")?;
    let output = Command::new(&program).output()?;
    assert_eq!(output.stdout, b"second\n");
    Ok(())
}
