const NAMED: [(u16, &str); 35] = [
    (36, "Return"),
    (48, "Tab"),
    (49, "Space"),
    (51, "Delete"),
    (53, "Escape"),
    (54, "Right Command"),
    (55, "Command"),
    (56, "Shift"),
    (57, "Caps Lock"),
    (58, "Option"),
    (59, "Control"),
    (60, "Right Shift"),
    (61, "Right Option"),
    (62, "Right Control"),
    (63, "Fn"),
    (64, "F17"),
    (79, "F18"),
    (80, "F19"),
    (90, "F20"),
    (96, "F5"),
    (97, "F6"),
    (98, "F7"),
    (99, "F3"),
    (100, "F8"),
    (101, "F9"),
    (103, "F11"),
    (105, "F13"),
    (106, "F16"),
    (107, "F14"),
    (109, "F10"),
    (111, "F12"),
    (113, "F15"),
    (118, "F4"),
    (120, "F2"),
    (122, "F1"),
];

pub(super) fn key_name(key: u16) -> String {
    NAMED
        .iter()
        .find(|(code, _)| *code == key)
        .map_or_else(|| format!("key {key}"), |(_, name)| (*name).to_owned())
}
