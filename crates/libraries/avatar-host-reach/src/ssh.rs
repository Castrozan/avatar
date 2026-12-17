#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectPatience {
    Probe,
    Command,
}

impl ConnectPatience {
    const fn connect_timeout_seconds(self) -> u32 {
        match self {
            Self::Probe => 5,
            Self::Command => 10,
        }
    }
}

#[must_use]
pub fn ssh_argv<Word: Into<String>>(
    host: &str,
    patience: ConnectPatience,
    remote: impl IntoIterator<Item = Word>,
) -> Vec<String> {
    let timeout = format!("ConnectTimeout={}", patience.connect_timeout_seconds());
    ["ssh", "-o", "BatchMode=yes", "-o", &timeout, host]
        .into_iter()
        .map(str::to_owned)
        .chain(remote.into_iter().map(Into::into))
        .collect()
}
