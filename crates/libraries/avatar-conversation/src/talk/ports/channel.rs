use avatar_floor::channel::{AddressedTo, Spoken};

use crate::talk::TalkFailure;

pub trait Channel {
    fn join(&mut self, member: &str, cursor: u64) -> Result<u64, TalkFailure>;
    fn cursor(&mut self, member: &str) -> Result<Option<u64>, TalkFailure>;
    fn advance(&mut self, member: &str, sequence: u64) -> Result<(), TalkFailure>;
    fn leave(&mut self, member: &str) -> Result<usize, TalkFailure>;
    fn note_spoken(&mut self, spoken: &Spoken) -> Result<(), TalkFailure>;
    fn addressed_to(&mut self, sequence: u64) -> Result<Option<AddressedTo>, TalkFailure>;
}
