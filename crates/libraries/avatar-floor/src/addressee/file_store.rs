use super::record::Addressee;
use super::store::{current, forget, hand_to};
use std::io;
use std::path::PathBuf;

pub trait AddresseeStore {
    fn current(&self) -> io::Result<Option<Addressee>>;
    fn hand_to(&self, addressee: &Addressee) -> io::Result<()>;
    fn forget(&self) -> io::Result<()>;
}

pub struct FileAddresseeStore {
    directory: PathBuf,
}

impl FileAddresseeStore {
    #[must_use]
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }
}

impl AddresseeStore for FileAddresseeStore {
    fn current(&self) -> io::Result<Option<Addressee>> {
        current(&self.directory)
    }

    fn hand_to(&self, addressee: &Addressee) -> io::Result<()> {
        hand_to(&self.directory, addressee)
    }

    fn forget(&self) -> io::Result<()> {
        forget(&self.directory)
    }
}
