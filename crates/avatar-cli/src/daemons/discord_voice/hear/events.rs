use std::io::Write;

use serde_json::Value;

pub(super) fn print(event: &Value) {
    let mut output = std::io::stdout().lock();
    if writeln!(output, "{event}").is_err() {
        std::process::exit(0);
    }
}
