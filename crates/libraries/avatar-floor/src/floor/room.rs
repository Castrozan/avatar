use super::boundaries::ServantCharacter;
use super::session::Session;
use crate::addressee::{Addressee, current, exclusive, showing_a_character, write};
use std::io;
use std::path::Path;

#[must_use]
pub fn addressee_of(session: &Session, heard_through: i64) -> Addressee {
    Addressee {
        pane: session.pane.clone(),
        servant: session.servant.clone(),
        heard_through,
        host: session.host.clone(),
    }
}

pub fn give_the_room_to(
    directory: &Path,
    addressee: &Addressee,
    character: &dyn ServantCharacter,
) -> io::Result<()> {
    let previous = replace_the_holder(directory, addressee)?;
    if previous.is_none_or(|held| held.servant != addressee.servant) {
        show_the_holder(directory, &addressee.servant, character)?;
    }
    Ok(())
}

fn replace_the_holder(directory: &Path, addressee: &Addressee) -> io::Result<Option<Addressee>> {
    let _lock = exclusive(directory)?;
    let previous = current(directory)?;
    write(directory, addressee)?;
    Ok(previous)
}

pub fn show_the_speaker(
    directory: &Path,
    servant: &str,
    character: &dyn ServantCharacter,
) -> io::Result<()> {
    let _lock = showing_a_character(directory)?;
    character.show_for(servant);
    Ok(())
}

pub fn show_the_holder(
    directory: &Path,
    servant_in_an_empty_room: &str,
    character: &dyn ServantCharacter,
) -> io::Result<()> {
    let _lock = showing_a_character(directory)?;
    let holder = current(directory)?.map(|held| held.servant);
    character.show_for(holder.as_deref().unwrap_or(servant_in_an_empty_room));
    Ok(())
}
