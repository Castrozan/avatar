const POLLS_WITHOUT_CALL_TO_END: u8 = 3;

#[derive(Clone, Debug, Default)]
pub struct CallWatch {
    joined: bool,
    polls_without_call: u8,
}

impl CallWatch {
    pub fn poll(&mut self, in_call: bool) -> bool {
        self.polls_without_call = match (in_call, self.joined) {
            (true, _) => 0,
            (false, true) => self.polls_without_call.saturating_add(1),
            (false, false) => self.polls_without_call,
        };
        self.joined |= in_call;
        self.ended()
    }

    #[must_use]
    pub fn ended(&self) -> bool {
        self.joined && self.polls_without_call >= POLLS_WITHOUT_CALL_TO_END
    }
}
