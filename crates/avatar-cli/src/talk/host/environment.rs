use nix::unistd::gethostname;

pub(crate) struct ProcessEnvironment;

impl ProcessEnvironment {
    pub(crate) fn variable(name: &str) -> Option<String> {
        std::env::var(name).ok()
    }

    pub(crate) fn hostname() -> String {
        gethostname()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    }
}
