use avatar_floor::channel::AddressedTo;
use avatar_floor::quiet::Entry;
use avatar_routing::hearing::everyone::addresses_everyone;
use avatar_routing::hearing::wake_phrase::WakeMatch;

use crate::listener::boundaries::Boundaries;
use crate::listener::failure::Boundary;

fn without_a_name(boundaries: Boundaries, turn: &Entry) -> AddressedTo {
    if addresses_everyone(&turn.text) {
        return AddressedTo::Everyone;
    }
    let holder = boundaries.seat.addressee().ok().flatten();
    holder.map_or(AddressedTo::Unknown, |held| {
        AddressedTo::Servant(held.servant)
    })
}

pub(super) fn note_the_addressee(
    boundaries: Boundaries,
    turn: &Entry,
    matched: Option<&WakeMatch>,
) -> Boundary<AddressedTo> {
    let to = matched.map_or_else(
        || without_a_name(boundaries, turn),
        |found| AddressedTo::Servant(found.session.servant.clone()),
    );
    let sequence = u64::try_from(turn.sequence).unwrap_or_default();
    boundaries.seat.note_addressee(sequence, &to)?;
    Ok(to)
}
