mod active_port;
mod bridge;
mod error;
mod evaluation;
mod locator;
mod page_reader;
mod session;
mod target;
mod uri_component;

pub use active_port::browser_debugger_url;
pub use bridge::{BridgeInjection, inject_bridge};
pub use error::BrowserError;
pub use locator::TargetLocator;
pub use page_reader::PageReader;
pub use session::{DevToolsSession, WebSocketDevToolsSession};
pub use target::{PageTarget, select_default_context_page, select_page_target};
