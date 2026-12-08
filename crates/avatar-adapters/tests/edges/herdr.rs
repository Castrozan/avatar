use avatar_adapters::commands::Herdr;

use crate::fakes::{TestResult, Tools};

const LISTING: &str = r#"{"result":{"panes":[
{"pane_id":"w1-1","agent":"claude"},
{"pane_id":"w1-2","focused":true},
"stray"]}}"#;

#[test]
fn herdr_names_the_focused_pane() -> TestResult {
    let body = format!("[ \"$2\" = list ] && cat <<'JSON'\n{LISTING}\nJSON");
    let tools = Tools::with(&[("herdr", &body)])?;
    let focused = Herdr::new(tools.programs()).focused_pane();
    assert_eq!(focused.as_deref(), Some("w1-2"));
    Ok(())
}

#[test]
fn a_missing_failing_or_garbled_herdr_names_no_focused_pane() -> TestResult {
    let tools = Tools::with(&[])?;
    let herdr = Herdr::new(tools.programs());
    assert_eq!(herdr.focused_pane(), None);
    tools.write("herdr", "echo not-json")?;
    assert_eq!(herdr.focused_pane(), None);
    tools.write("herdr", &format!("cat <<'JSON'\n{LISTING}\nJSON\nexit 1"))?;
    assert_eq!(herdr.focused_pane(), None);
    Ok(())
}
