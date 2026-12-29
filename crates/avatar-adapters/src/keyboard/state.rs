pub(super) const KEY_CODES: u16 = 128;

#[cfg(target_os = "macos")]
mod quartz {
    const COMBINED_SESSION_STATE: i32 = 0;

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGEventSourceKeyState(state: i32, key: u16) -> bool;
    }

    pub(super) fn is_down(key: u16) -> bool {
        unsafe { CGEventSourceKeyState(COMBINED_SESSION_STATE, key) }
    }
}

#[cfg(target_os = "macos")]
pub(super) const READABLE: bool = true;

#[cfg(not(target_os = "macos"))]
pub(super) const READABLE: bool = false;

#[cfg(target_os = "macos")]
pub(super) fn held_now() -> Vec<u16> {
    (0..KEY_CODES).filter(|&key| quartz::is_down(key)).collect()
}

#[cfg(not(target_os = "macos"))]
pub(super) fn held_now() -> Vec<u16> {
    Vec::new()
}
