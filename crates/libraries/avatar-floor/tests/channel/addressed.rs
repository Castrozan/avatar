use avatar_floor::channel::{AddressedTo, addressed_to, note};
use tempfile::tempdir;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn judged(
    directory: &tempfile::TempDir,
    sequence: u64,
) -> Result<Option<AddressedTo>, std::io::Error> {
    addressed_to(directory.path(), sequence)
}

#[test]
fn a_line_nobody_judged_has_no_addressee() -> TestResult {
    let directory = tempdir()?;
    assert_eq!(judged(&directory, 3)?, None);
    Ok(())
}

#[test]
fn a_noted_line_reads_back_as_noted() -> TestResult {
    let directory = tempdir()?;
    let cu = AddressedTo::Servant("Cu Chulainn (Caster)".to_owned());
    note(directory.path(), 3, &cu)?;
    note(directory.path(), 4, &AddressedTo::Everyone)?;
    note(directory.path(), 5, &AddressedTo::Unknown)?;
    assert_eq!(judged(&directory, 3)?, Some(cu));
    assert_eq!(judged(&directory, 4)?, Some(AddressedTo::Everyone));
    assert_eq!(judged(&directory, 5)?, Some(AddressedTo::Unknown));
    Ok(())
}

#[test]
fn the_latest_note_for_a_line_wins() -> TestResult {
    let directory = tempdir()?;
    note(directory.path(), 3, &AddressedTo::Unknown)?;
    note(directory.path(), 3, &AddressedTo::Everyone)?;
    assert_eq!(judged(&directory, 3)?, Some(AddressedTo::Everyone));
    Ok(())
}

#[test]
fn notes_are_stored_one_json_object_per_line() -> TestResult {
    let directory = tempdir()?;
    let ruri = AddressedTo::Servant("Ruri".to_owned());
    note(directory.path(), 3, &ruri)?;
    note(directory.path(), 4, &AddressedTo::Everyone)?;
    let text = std::fs::read_to_string(directory.path().join("addressed.jsonl"))?;
    let expected = "{\"sequence\":3,\"to\":{\"kind\":\"servant\",\"servant\":\"Ruri\"}}\n\
                    {\"sequence\":4,\"to\":{\"kind\":\"everyone\"}}\n";
    assert_eq!(text, expected);
    Ok(())
}
