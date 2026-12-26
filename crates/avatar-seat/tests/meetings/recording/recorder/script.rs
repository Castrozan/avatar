use avatar_seat::meetings::recording::observation::{Caption, PageObservation};
use avatar_seat::meetings::recording::ports::Listening;
use avatar_transcript::archive::line::Line;
use avatar_transcript::archive::ports::Attribution;
use avatar_transcript::archive::utterance::{HeardUtterance, KeptUtterance};

pub(super) struct Script {
    pub(super) started: f64,
    pub(super) observations: Vec<Option<PageObservation>>,
    pub(super) utterances: Vec<KeptUtterance>,
    pub(super) named: Vec<Line>,
    pub(super) waits: usize,
    pub(super) listening: Listening,
    pub(super) hears_for: usize,
    pub(super) application: Option<&'static str>,
    pub(super) connecting: Option<f64>,
    pub(super) final_transcript: Result<Vec<HeardUtterance>, String>,
}

pub(super) type Written = (i64, Option<String>, Option<String>);

fn caption(speaker: &str, text: &str) -> Caption {
    let (speaker, text) = (speaker.into(), text.into());
    Caption { speaker, text }
}

pub(super) fn in_call(screen: Option<Vec<u8>>) -> PageObservation {
    let spoken = [("Ada", "zibble wobber"), ("Grace", "plonk farrow")];
    PageObservation {
        in_call: true,
        muted: Some(false),
        captions_visible: true,
        captions: spoken.map(|(speaker, text)| caption(speaker, text)).into(),
        presenter: Some("Grace".into()),
        screen,
    }
}

pub(super) fn utterance(id: i64, span: (f64, f64), source: &str, text: &str) -> KeptUtterance {
    let heard = HeardUtterance {
        started_at: span.0,
        ended_at: span.1,
        source: source.into(),
        text: text.into(),
        voice: None,
    };
    KeptUtterance { id, heard }
}

const SILENT_CALL: Script = Script {
    started: 0.0,
    observations: Vec::new(),
    utterances: Vec::new(),
    named: Vec::new(),
    waits: 1000,
    listening: Listening::Started,
    hears_for: usize::MAX,
    application: Some("google_meet"),
    connecting: None,
    final_transcript: Ok(Vec::new()),
};

pub(super) fn script(started: f64) -> Script {
    Script {
        started,
        ..SILENT_CALL
    }
}

pub(super) fn call_for(polls: usize) -> Script {
    let shared = || Some(in_call(Some(vec![40u8; 576])));
    Script {
        observations: (0..polls).map(|_| shared()).collect(),
        utterances: vec![
            utterance(1, (100.0, 100.5), "meeting", "Zibble, wobber!"),
            utterance(2, (102.0, 103.0), "meeting", "plonk farrow"),
            utterance(3, (103.0, 103.5), "human", "quix"),
        ],
        ..script(100.0)
    }
}

pub(super) fn written_fields(attribution: &Attribution) -> Written {
    let Attribution {
        utterance_id,
        speaker,
        audience,
    } = attribution.clone();
    (utterance_id, speaker, audience)
}
