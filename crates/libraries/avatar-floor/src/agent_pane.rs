pub const HERDR_PANE_VARIABLE: &str = "HERDR_PANE_ID";
pub const REX_BLOCK_VARIABLE: &str = "REX_BLOCK";

#[must_use]
pub fn agent_pane(variable: impl Fn(&str) -> Option<String>) -> Option<String> {
    [HERDR_PANE_VARIABLE, REX_BLOCK_VARIABLE]
        .into_iter()
        .find_map(|name| variable(name).filter(|pane| !pane.is_empty()))
}
