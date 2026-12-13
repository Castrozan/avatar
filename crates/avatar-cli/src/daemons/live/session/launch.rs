use std::io;
use std::sync::Arc;

use avatar_floor::quiet::Seat;
use avatar_live::boundaries::{Console, HolderLookup};
use avatar_live::client::LiveClient;
use avatar_live::client::provisioning::AgentApi;
use avatar_live::session::{PROVIDER, RATE};
use avatar_live::voices::voice_of_the_room_holder;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use super::Environment;
use super::brief::configured_brief;
use super::seat::configured_seat;
use super::tasks::Launch;
use crate::daemons::live::devices::{RoomSpeaker, stream_microphone};
use crate::daemons::live::records::{RoomHolder, RunClock, StandardOutput, VoiceChoice};
use crate::daemons::live::room::Room;
use crate::daemons::live::shutdown::Shutdown;
use crate::daemons::live::voice::{Connector, Occasion, Occurrence, VoiceHandle, voice_line};

pub(super) struct Running {
    pub(super) voice: VoiceHandle,
    pub(super) actor: JoinHandle<()>,
    pub(super) hall: JoinHandle<Room>,
    pub(super) microphone: JoinHandle<()>,
    pub(super) follower: JoinHandle<()>,
}

pub(super) struct Foundation {
    pub(super) seat: Seat,
    pub(super) holders: RoomHolder,
    pub(super) choice: VoiceChoice,
    pub(super) connector: Connector,
    pub(super) first_voice: String,
}

pub(super) type Received = mpsc::UnboundedReceiver<Occurrence>;

pub(super) async fn guarded<Output>(
    shutdown: Arc<Shutdown>,
    work: impl Future<Output = Output>,
) -> Output {
    let output = work.await;
    shutdown.request();
    output
}

fn announce(conversation: Option<String>) {
    let conversation = conversation.unwrap_or_else(|| "None".to_owned());
    StandardOutput.print(&format!("{PROVIDER} live, conversation {conversation}"));
}

async fn provisioned(environment: &Environment, holders: &mut RoomHolder) -> io::Result<Connector> {
    let occasion = Occasion {
        in_a_call: configured_seat(&environment.directory)? == Seat::Discord,
        brief: configured_brief(&environment.directory)?,
    };
    let holder = holders.current().map(|found| found.servant);
    let api = AgentApi::new(&environment.endpoint, &environment.api_key);
    Connector::provisioned(api, holder.as_deref(), occasion).await
}

async fn awaited_floor(environment: &Environment) -> (RoomHolder, VoiceChoice, String) {
    let mut holders = RoomHolder::new(environment.directory.clone());
    let choice = VoiceChoice::from_environment();
    let choose = |name: &str| choice.voice_for_servant(name);
    let first_voice = voice_of_the_room_holder(&mut holders, &mut RunClock::new(), choose).await;
    (holders, choice, first_voice)
}

impl Foundation {
    async fn new(environment: &Environment) -> io::Result<Self> {
        let (mut holders, choice, first_voice) = awaited_floor(environment).await;
        Ok(Self {
            seat: configured_seat(&environment.directory)?,
            connector: provisioned(environment, &mut holders).await?,
            holders,
            choice,
            first_voice,
        })
    }

    async fn connect(&self) -> io::Result<LiveClient> {
        let opened = self.connector.connect(&self.first_voice, false).await;
        let (client, conversation) = opened.map_err(io::Error::other)?;
        announce(conversation);
        Ok(client)
    }
}

pub(super) async fn launch(
    environment: &Environment,
    shutdown: &Arc<Shutdown>,
) -> io::Result<Running> {
    let foundation = Foundation::new(environment).await?;
    let client = foundation.connect().await?;
    let speaker = RoomSpeaker::start(RATE, foundation.seat, Arc::clone(shutdown))?;
    let (voice, line, received) = voice_line();
    let launch = Launch::new((environment, shutdown), foundation, voice);
    Ok(launch.running(client, speaker, (line, received)))
}

pub(super) async fn report_microphone(device: String, voice: VoiceHandle, shutdown: Arc<Shutdown>) {
    match stream_microphone(device, voice).await {
        Ok(()) => shutdown.request(),
        Err(failure) => shutdown.fail(failure.to_string()),
    }
}
