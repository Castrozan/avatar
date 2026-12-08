use avatar_floor::addressee::Addressee;
use avatar_floor::agent_pane::as_the_caller;

#[must_use]
pub fn opening_as(woken: &Addressee, open: &[String]) -> Vec<String> {
    let caller = as_the_caller(Some(&woken.pane), woken.host.as_deref());
    caller.into_iter().chain(open.iter().cloned()).collect()
}
