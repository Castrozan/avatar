const PUSH_TO_TALK_SHARE: f64 = 0.5;
const SHORTEST_PUSH_SECONDS: f64 = 0.8;
const STRANGER_OBSERVATION: &str = "The voice is not one the room knows, so another person may be speaking.";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HeldKeys {
    pub keys: Vec<String>,
    pub seconds: f64,
}

impl HeldKeys {
    #[must_use]
    pub fn pushed_to_talk(&self, spoke_for: f64) -> bool {
        !self.keys.is_empty()
            && self.seconds >= SHORTEST_PUSH_SECONDS
            && self.seconds >= PUSH_TO_TALK_SHARE * spoke_for
    }

    #[must_use]
    pub fn push_to_talk_observation(&self, spoke_for: f64) -> Option<String> {
        self.pushed_to_talk(spoke_for).then(|| {
            format!(
                "The person held {} down for {:.1} of the {:.1} s they spoke, as people do to dictate into another app with push-to-talk.",
                self.keys.join("+"),
                self.seconds,
                spoke_for
            )
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Signals {
    pub pushed_to_talk: bool,
    pub stranger: bool,
    pub observations: Vec<String>,
}

impl Signals {
    #[must_use]
    pub fn of(held: &HeldKeys, spoke_for: f64, stranger: bool) -> Self {
        let pushed = held.push_to_talk_observation(spoke_for);
        Self {
            pushed_to_talk: pushed.is_some(),
            stranger,
            observations: pushed
                .into_iter()
                .chain(stranger.then(|| STRANGER_OBSERVATION.to_owned()))
                .collect(),
        }
    }

    #[must_use]
    pub const fn is_doubtful(&self) -> bool {
        self.pushed_to_talk || self.stranger
    }
}
