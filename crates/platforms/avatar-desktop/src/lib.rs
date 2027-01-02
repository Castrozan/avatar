#[cfg(target_os = "macos")]
mod mac;

#[cfg(target_os = "macos")]
pub use mac::stand;

pub struct Standing {
    pub url: String,
    pub width: f64,
    pub height: f64,
}
