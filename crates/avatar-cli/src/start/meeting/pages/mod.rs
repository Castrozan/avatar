pub(super) struct MeetingApplication {
    pub(super) name: &'static str,
    pub(super) url_fragment: &'static str,
    source: &'static str,
}

pub(super) static MEETING_APPLICATIONS: [MeetingApplication; 1] = [MeetingApplication {
    name: "google_meet",
    url_fragment: "meet.google.com",
    source: include_str!("google_meet.js"),
}];

#[derive(Clone, Copy)]
pub(super) enum PageRequest {
    Observe,
    Capture,
}

impl MeetingApplication {
    pub(super) fn expression(&self, request: PageRequest) -> String {
        let argument = match request {
            PageRequest::Observe => "observe",
            PageRequest::Capture => "capture",
        };
        format!("({})({argument:?})", self.source.trim())
    }
}
