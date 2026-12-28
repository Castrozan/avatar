use super::MacRoom;
use crate::talk::SeatProbe;

impl<Talk> SeatProbe for MacRoom<Talk> {
    fn seat_did_not_attach_message(&self) -> String {
        let browser = self.config.browser_name();
        format!("The conversation page did not attach; check that {browser} may use the microphone")
    }
}
