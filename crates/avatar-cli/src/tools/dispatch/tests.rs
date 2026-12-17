use std::cell::RefCell;

use super::*;

type Calls = RefCell<Vec<&'static str>>;

fn options(words: &[&str]) -> DispatchOptions {
    DispatchOptions {
        arguments: words.iter().map(|word| (*word).to_owned()).collect(),
    }
}

fn claim_granted(calls: &Calls, granted: bool) -> impl FnOnce() -> io::Result<bool> + '_ {
    move || {
        calls.borrow_mut().push("claim");
        Ok(granted)
    }
}

fn dispatched(calls: &Calls) -> impl FnOnce(&[String]) -> io::Result<ExitCode> + '_ {
    |_| {
        calls.borrow_mut().push("dispatch");
        Ok(ExitCode::SUCCESS)
    }
}

fn outcome_of(
    words: &[&str],
    role: Role,
    granted: bool,
) -> io::Result<(ExitCode, Vec<&'static str>)> {
    let calls = Calls::default();
    let exit = claim_then_dispatch(
        &options(words),
        role,
        claim_granted(&calls, granted),
        dispatched(&calls),
    )?;
    Ok((exit, calls.into_inner()))
}

#[test]
fn a_host_speaking_claims_the_floor_and_then_dispatches() -> io::Result<()> {
    let (exit, calls) = outcome_of(&["speak", "hello"], Role::Host, true)?;
    assert_eq!(calls, ["claim", "dispatch"]);
    assert_eq!(exit, ExitCode::SUCCESS);
    Ok(())
}

#[test]
fn a_host_refused_the_floor_exits_one_without_dispatching() -> io::Result<()> {
    let (exit, calls) = outcome_of(&["speak", "hello"], Role::Host, false)?;
    assert_eq!(calls, ["claim"]);
    assert_eq!(exit, ExitCode::FAILURE);
    Ok(())
}

#[test]
fn a_remote_speaking_dispatches_without_claiming() -> io::Result<()> {
    let (exit, calls) = outcome_of(&["speak", "hello"], Role::Remote, false)?;
    assert_eq!(calls, ["dispatch"]);
    assert_eq!(exit, ExitCode::SUCCESS);
    Ok(())
}

#[test]
fn a_claim_that_cannot_be_read_is_an_error_and_dispatches_nothing() {
    let calls = Calls::default();
    let unreadable = || Err(io::Error::other("no session directory"));
    let words = options(&["speak", "hello"]);
    let outcome = claim_then_dispatch(&words, Role::Host, unreadable, dispatched(&calls));
    assert!(outcome.is_err());
    assert!(calls.into_inner().is_empty());
}

#[test]
fn a_host_dispatching_anything_but_speech_claims_nothing() -> io::Result<()> {
    let (_, calls) = outcome_of(&["character", "witch"], Role::Host, false)?;
    assert_eq!(calls, ["dispatch"]);
    Ok(())
}
