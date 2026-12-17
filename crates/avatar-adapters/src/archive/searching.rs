#[must_use]
pub(super) fn match_expression(search: Option<&str>) -> Option<String> {
    let terms: Vec<String> = search?
        .split(|character: char| character.is_whitespace() || character == '\0')
        .filter(|term| !term.is_empty())
        .map(quoted)
        .collect();
    (!terms.is_empty()).then(|| terms.join(" "))
}

fn quoted(term: &str) -> String {
    format!("\"{}\"", term.replace('"', "\"\""))
}
