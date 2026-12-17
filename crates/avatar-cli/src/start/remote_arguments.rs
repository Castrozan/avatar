use std::iter::once;

use super::{MeetingSeat, StartOptions};

impl StartOptions {
    pub(crate) fn mac_arguments(&self) -> Vec<String> {
        let seat = matches!(self.seat, MeetingSeat::Remote).then_some(["--seat", "remote"]);
        let isolated = self.virtual_only.then_some(["--virtual-only"]);
        let flags = seat
            .into_iter()
            .flatten()
            .chain(isolated.into_iter().flatten());
        once("start").chain(flags).map(str::to_owned).collect()
    }
}
