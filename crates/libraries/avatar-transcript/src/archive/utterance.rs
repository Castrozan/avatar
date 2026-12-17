#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoiceKind {
    Enrolled,
    Cluster,
}

impl VoiceKind {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Enrolled => "enrolled",
            Self::Cluster => "cluster",
        }
    }

    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        [Self::Enrolled, Self::Cluster]
            .into_iter()
            .find(|kind| kind.name() == name)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Voice {
    pub label: String,
    pub kind: VoiceKind,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeardUtterance {
    pub started_at: f64,
    pub ended_at: f64,
    pub source: String,
    pub text: String,
    pub voice: Option<Voice>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeptUtterance {
    pub id: i64,
    pub heard: HeardUtterance,
}
