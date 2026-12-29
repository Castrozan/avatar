use crate::talk::ports::Boundaries;
use crate::talk::state::addressee::current;

pub fn drop_queued_voice_lines(boundary: &mut impl Boundaries) {
    let addressee = match current(boundary) {
        Ok(Some(addressee)) => addressee,
        Ok(None) => return,
        Err(failure) => return report(boundary, &failure),
    };
    if let Err(failure) = boundary.drop_queued_voice_lines(&addressee) {
        report(boundary, &failure);
    }
}

fn report(boundary: &mut impl Boundaries, failure: &impl std::fmt::Display) {
    boundary.print_err(&format!(
        "Could not drop the voice lines still queued for the agent: {failure}\n"
    ));
}
