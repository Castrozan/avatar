use avatar_floor::addressee::{
    Addressee, AddresseeStore, FileAddresseeStore, addresses, current, forget, hand_to,
    hermes_pane, holds_without_a_pane,
};
use proptest::prelude::*;
use tempfile::{TempDir, tempdir};

pub(crate) fn addressee(
    pane: &str,
    servant: &str,
    heard_through: i64,
    host: Option<String>,
) -> Addressee {
    Addressee {
        pane: pane.to_owned(),
        servant: servant.to_owned(),
        heard_through,
        host,
    }
}

fn ruri() -> Addressee {
    Addressee {
        pane: "pane-1".to_owned(),
        servant: "Ruri".to_owned(),
        heard_through: 7,
        host: None,
    }
}

#[test]
fn nothing_is_current_in_an_empty_directory() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempdir()?;
    assert_eq!(current(directory.path())?, None);
    Ok(())
}

#[test]
fn a_handed_addressee_is_current_and_stored_as_python_stores_it()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempdir()?;
    hand_to(directory.path(), &ruri())?;
    let text = std::fs::read_to_string(directory.path().join("addressee.json"))?;
    let expected = r#"{"pane":"pane-1","servant":"Ruri","heard_through":7,"host":null}"#;
    assert_eq!(text, expected);
    assert_eq!(current(directory.path())?, Some(ruri()));
    Ok(())
}

#[test]
fn forgetting_removes_the_addressee_and_is_idempotent() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempdir()?;
    hand_to(directory.path(), &ruri())?;
    forget(directory.path())?;
    forget(directory.path())?;
    assert_eq!(current(directory.path())?, None);
    Ok(())
}

#[test]
fn addresses_follows_the_pane_rule() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempdir()?;
    assert!(addresses(directory.path(), Some("any"))?);
    hand_to(directory.path(), &ruri())?;
    assert!(addresses(directory.path(), Some("pane-1"))?);
    assert!(addresses(directory.path(), None)?);
    assert!(!addresses(directory.path(), Some("pane-2"))?);
    Ok(())
}

#[test]
fn hermes_panes_hold_without_a_pane() {
    let hermes = Addressee {
        pane: hermes_pane("silver"),
        ..ruri()
    };
    assert!(holds_without_a_pane(&hermes));
    assert!(!holds_without_a_pane(&ruri()));
}

proptest! {
    #[test]
    fn a_handed_addressee_reads_back_unchanged(
        pane in ".*",
        servant in ".*",
        heard_through in any::<i64>(),
        host in proptest::option::of(".*"),
    ) {
        let root = TempDir::new().map_err(|error| TestCaseError::fail(error.to_string()))?;
        let store = FileAddresseeStore::new(root.path());
        let handed = addressee(&pane, &servant, heard_through, host);
        store.hand_to(&handed).map_err(|error| TestCaseError::fail(error.to_string()))?;
        let read_back = store.current().map_err(|error| TestCaseError::fail(error.to_string()))?;
        prop_assert_eq!(read_back, Some(handed));
    }
}
