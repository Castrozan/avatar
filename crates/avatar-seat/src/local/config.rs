use std::path::Path;

const WINDOW_PROFILE: &str = ".local/share/avatar/window-browser";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeatConfig {
    pub browser_application: String,
    pub home: String,
}

impl SeatConfig {
    #[must_use]
    pub fn browser_name(&self) -> String {
        let stem = Path::new(&self.browser_application).file_stem();
        stem.map_or_else(String::new, |name| name.to_string_lossy().into_owned())
    }
    #[must_use]
    pub fn window_profile_flag(&self) -> String {
        format!("--user-data-dir={}/{WINDOW_PROFILE}", self.home)
    }
}
