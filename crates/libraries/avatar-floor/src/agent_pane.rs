pub const HERDR_PANE_VARIABLE: &str = "HERDR_PANE_ID";
pub const REX_BLOCK_VARIABLE: &str = "REX_BLOCK";
pub const CALLER_HOST_VARIABLE: &str = "AVATAR_CALLER_HOST";
pub const THIS_HOST_VARIABLE: &str = "AVATAR_AGENT_HOST";

#[must_use]
pub fn agent_pane(variable: impl Fn(&str) -> Option<String>) -> Option<String> {
    [HERDR_PANE_VARIABLE, REX_BLOCK_VARIABLE]
        .into_iter()
        .find_map(|name| variable(name).filter(|pane| !pane.is_empty()))
}

#[must_use]
pub fn is_a_host_name(text: &str) -> bool {
    let mut characters = text.chars();
    let starts = characters
        .next()
        .is_some_and(|first| first.is_ascii_alphanumeric());
    starts && characters.all(|rest| rest.is_ascii_alphanumeric() || rest == '.' || rest == '-')
}

#[must_use]
pub fn caller_host(variable: impl Fn(&str) -> Option<String>) -> Option<String> {
    let named = variable(CALLER_HOST_VARIABLE).filter(|host| is_a_host_name(host));
    named.filter(|host| variable(THIS_HOST_VARIABLE).as_ref() != Some(host))
}

#[must_use]
pub fn as_the_caller(pane: Option<&str>, host: Option<&str>) -> Vec<String> {
    let Some(pane) = pane.filter(|pane| !pane.is_empty()) else {
        return Vec::new();
    };
    let from = host.filter(|host| !host.is_empty());
    let host_word = from.map(|host| format!("{CALLER_HOST_VARIABLE}={host}"));
    let pane_word = format!("{HERDR_PANE_VARIABLE}={pane}");
    ["env".to_owned(), pane_word]
        .into_iter()
        .chain(host_word)
        .collect()
}
