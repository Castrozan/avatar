use std::io;

use avatar_live::client::provisioning::{AgentApi, provision, signed_url};
use avatar_live::client::{ClientError, LiveClient, SessionRequest};
use avatar_live::session::Situation;
use avatar_routing::names::spoken_names::called_name;
use tokio::sync::mpsc;

use super::handle::{Change, Reconnection, Replacement, VoiceCommand};

#[derive(Clone)]
pub(crate) struct Connector {
    api: AgentApi,
    agent: String,
    occasion: Occasion,
}

#[derive(Clone)]
pub(crate) struct Occasion {
    pub(crate) in_a_call: bool,
    pub(crate) brief: Option<String>,
}

type Opened = (LiveClient, Option<String>);

fn reconnection(step: Reconnection) -> VoiceCommand {
    VoiceCommand::Reconnect(step)
}

fn replacement_of(opened: Result<Opened, ClientError>, change: Change) -> VoiceCommand {
    match opened {
        Ok((client, _)) => reconnection(Reconnection::Replace(Replacement {
            client,
            done: change.done,
        })),
        Err(failure) => reconnection(Reconnection::Failed(failure.to_string())),
    }
}

fn names_calling(holder: Option<&str>) -> Vec<String> {
    holder.and_then(called_name).into_iter().collect()
}

impl Connector {
    pub(crate) async fn provisioned(
        api: AgentApi,
        holder: Option<&str>,
        occasion: Occasion,
    ) -> io::Result<Self> {
        let provisioned = provision(&api, &names_calling(holder)).await;
        let agent = provisioned.map_err(io::Error::other)?;
        Ok(Self {
            api,
            agent,
            occasion,
        })
    }

    fn situation(&self, taking_over: bool) -> Situation<'_> {
        Situation {
            taking_over,
            in_a_call: self.occasion.in_a_call,
            brief: self.occasion.brief.as_deref(),
        }
    }

    pub(crate) async fn connect(
        &self,
        speaking_voice: &str,
        taking_over: bool,
    ) -> Result<Opened, ClientError> {
        let url = signed_url(&self.api, &self.agent).await?;
        let request = SessionRequest {
            url: &url,
            speaking_voice,
            situation: self.situation(taking_over),
        };
        LiveClient::connect(&request).await
    }

    pub(crate) async fn replace(
        self,
        change: Change,
        commands: mpsc::UnboundedSender<VoiceCommand>,
    ) {
        let opened = self.connect(&change.voice, true).await;
        let _ = commands.send(replacement_of(opened, change));
    }
}
