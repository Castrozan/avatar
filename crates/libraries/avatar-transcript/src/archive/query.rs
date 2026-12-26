#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeetingChoice {
    Id(i64),
    Latest,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Query {
    pub since: Option<f64>,
    pub until: Option<f64>,
    pub meeting: Option<MeetingChoice>,
    pub speaker: Option<String>,
    pub source: Option<String>,
    pub search: Option<String>,
    pub limit: Option<usize>,
}

impl Query {
    #[must_use]
    pub const fn last(limit: usize) -> Self {
        Self {
            since: None,
            until: None,
            meeting: None,
            speaker: None,
            source: None,
            search: None,
            limit: Some(limit),
        }
    }

    #[must_use]
    pub const fn of_meeting(meeting: i64) -> Self {
        Self {
            since: None,
            until: None,
            meeting: Some(MeetingChoice::Id(meeting)),
            speaker: None,
            source: None,
            search: None,
            limit: None,
        }
    }
}
