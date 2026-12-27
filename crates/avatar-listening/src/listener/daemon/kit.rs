use crate::barge_in::decision::{BargeIn, Reply, VoiceActivity};
use crate::listener::capture::{Attention, BargeInHearing, CaptureLauncher};
use crate::turn_detector::TurnFinishedJudge;

pub trait ListenerKit: Sync {
    type Launcher: CaptureLauncher;
    type Judge: TurnFinishedJudge;
    type Hearing: BargeInHearing;
    type Listening: Attention;

    fn launcher(&self) -> Self::Launcher;
    fn judge(&self) -> Self::Judge;
    fn hearing(&self) -> Self::Hearing;
    fn attention(&self) -> Self::Listening;
}

pub fn barge_in_hearing<Speaker: Reply, Activity: VoiceActivity>(
    reply: Speaker,
    voice_activity: Activity,
) -> BargeIn<Speaker, Activity> {
    BargeIn::new(reply, voice_activity)
}
