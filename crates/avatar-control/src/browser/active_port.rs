#[must_use]
pub fn browser_debugger_url(active_port_text: &str) -> Option<String> {
    let mut lines = active_port_text.lines().map(str::trim);
    let port = lines.next()?.parse::<u16>().ok().filter(|port| *port > 0)?;
    let path = lines.next().filter(|path| path.starts_with('/'))?;
    Some(format!("ws://127.0.0.1:{port}{path}"))
}
