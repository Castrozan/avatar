pub(crate) mod kick;
pub(crate) mod twitch;
pub(crate) mod youtube;

use reqwest::Client;

pub(crate) type Failure = Box<dyn std::error::Error + Send + Sync>;

const NAME: &str = concat!(
    "Mozilla/5.0 (compatible; avatar/",
    env!("CARGO_PKG_VERSION"),
    ")"
);

pub(crate) fn client() -> Result<Client, Failure> {
    Ok(Client::builder().user_agent(NAME).build()?)
}
