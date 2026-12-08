use avatar_floor::agent_pane::{CALLER_HOST_VARIABLE, THIS_HOST_VARIABLE, caller_host};

fn called_from(caller: &str) -> Option<String> {
    caller_host(|name| match name {
        CALLER_HOST_VARIABLE => Some(caller.to_owned()),
        THIS_HOST_VARIABLE => Some("here".to_owned()),
        _ => None,
    })
}

#[test]
fn a_caller_is_another_machine_with_a_host_name() {
    assert_eq!(called_from("elsewhere").as_deref(), Some("elsewhere"));
    assert_eq!(called_from("here"), None);
    assert_eq!(called_from("-o ProxyCommand=true"), None);
}
