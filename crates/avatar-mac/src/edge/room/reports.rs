use avatar_conversation::talk::effects::report_lines::{closed_line, left_line, status_line};
use avatar_conversation::talk::ports::Boundaries;
use avatar_conversation::talk::state::channel::last_heard;

use super::MacRoom;
use crate::session::Console;
use crate::talk::Reports;

impl<Boundary: Boundaries> Reports for MacRoom<Boundary> {
    fn print_status(&mut self, is_open: bool, live: bool, seat: Option<&str>) {
        let heard = last_heard(&mut self.talk).unwrap_or(0);
        self.print_line(&status_line(is_open, live, seat, heard));
    }

    fn print_left(&mut self) {
        self.print_line(&left_line());
    }

    fn print_closed(&mut self) {
        self.print_line(&closed_line());
    }
}
