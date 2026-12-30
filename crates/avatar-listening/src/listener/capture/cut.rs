#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CutPart {
    Whole,
    Start,
    End,
}

impl CutPart {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Whole => "whole",
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cut {
    pub part: CutPart,
    pub started_at: f64,
    pub seconds: f64,
    pub closest: Option<f64>,
    pub needed: Option<f64>,
}

impl Cut {
    #[must_use]
    pub fn described(&self, source: &str) -> String {
        let seconds = self.seconds;
        let Some(needed) = self.needed else {
            let part = self.part.name();
            return format!("Cut {seconds:.1} s off the {part} of {source} speech: another voice");
        };
        let closest = self
            .closest
            .map_or_else(|| "none".to_owned(), |closest| format!("{closest:.2}"));
        format!(
            "Ignored {seconds:.1} s of {source} speech: closest enrolled voice {closest}, needs {needed:.2}"
        )
    }
}
