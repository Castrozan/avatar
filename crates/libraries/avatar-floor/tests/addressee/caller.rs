use avatar_floor::agent_pane::{CALLER_HOST_VARIABLE, caller_host};

const THIS_HOST: &str = "here";

fn called_from(caller: &str) -> Option<String> {
    let variable = |name: &str| (name == CALLER_HOST_VARIABLE).then(|| caller.to_owned());
    caller_host(variable, Some(THIS_HOST))
}

#[test]
fn a_caller_is_another_machine_with_a_host_name() {
    assert_eq!(called_from("elsewhere").as_deref(), Some("elsewhere"));
    assert_eq!(called_from("here"), None);
    assert_eq!(called_from("-o ProxyCommand=true"), None);
}
