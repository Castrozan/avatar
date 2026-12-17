use avatar_host_reach::{ConnectPatience, ssh_argv};
use proptest::prelude::*;

fn spaced(argv: &[String]) -> String {
    argv.join(" ")
}

#[test]
fn a_probe_waits_five_seconds_to_connect() {
    let argv = ssh_argv("mac", ConnectPatience::Probe, ["true"]);
    assert_eq!(
        spaced(&argv),
        "ssh -o BatchMode=yes -o ConnectTimeout=5 mac true"
    );
}

#[test]
fn a_command_waits_ten_seconds_to_connect() {
    let argv = ssh_argv("mac", ConnectPatience::Command, ["avatar status"]);
    assert_eq!(argv.len(), 7);
    assert_eq!(
        spaced(&argv),
        "ssh -o BatchMode=yes -o ConnectTimeout=10 mac avatar status"
    );
}

proptest! {
    #[test]
    fn the_remote_words_follow_the_host_exactly_as_given(
        host in "[a-z]{1,8}",
        remote in prop::collection::vec(".*", 0..5),
    ) {
        let argv = ssh_argv(&host, ConnectPatience::Command, remote.clone());
        prop_assert_eq!(&argv[5], &host);
        prop_assert_eq!(&argv[6..], remote.as_slice());
    }
}
