use avatar_control::browser::browser_debugger_url;
use proptest::prelude::*;

proptest! {
    #[test]
    fn valid_port_and_path_become_a_local_websocket_url(port in 1u16.., identifier in "[a-z0-9-]{1,36}") {
        let text = format!("{port}\n/devtools/browser/{identifier}\n");
        let expected = format!("ws://127.0.0.1:{port}/devtools/browser/{identifier}");
        prop_assert_eq!(browser_debugger_url(&text), Some(expected));
    }

    #[test]
    fn a_first_line_that_is_not_a_port_gives_nothing(first in "[a-z ]{0,8}", path in "/[a-z/]{0,20}") {
        prop_assert_eq!(browser_debugger_url(&format!("{first}\n{path}")), None);
    }

    #[test]
    fn a_missing_or_relative_path_gives_nothing(port in 1u16.., path in "[a-z][a-z/]{0,20}") {
        prop_assert_eq!(browser_debugger_url(&port.to_string()), None);
        prop_assert_eq!(browser_debugger_url(&format!("{port}\n{path}")), None);
    }
}
