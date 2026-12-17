use avatar_host_reach::{ConnectPatience, join, ssh_argv};

pub(super) fn a2a_words(host: Option<&str>, arguments: &[String]) -> Vec<String> {
    let command: Vec<String> = std::iter::once("a2a".to_owned())
        .chain(arguments.iter().cloned())
        .collect();
    let Some(host) = host else {
        return command;
    };
    ssh_argv(host, ConnectPatience::Command, [join(&command)])
}
