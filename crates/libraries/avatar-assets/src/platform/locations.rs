use std::path::{Path, PathBuf};

use crate::platform::chosen::{ModelLocations, PageLocations, VoiceLocations};
use crate::platform::environment::Environment;
use crate::platform::layout::DataDirectory;
use crate::resolve::Asset;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AssetLocations {
    pub data_directory: Option<PathBuf>,
    pub ordinary_words: Vec<PathBuf>,
    pub pages: PageLocations,
    pub voices: VoiceLocations,
    pub models: ModelLocations,
}

impl AssetLocations {
    #[must_use]
    pub fn data(&self, environment: &impl Environment) -> DataDirectory {
        DataDirectory::locate(self.data_directory.clone(), environment)
    }

    pub(crate) fn chosen(&self, asset: Asset) -> Option<&Path> {
        self.pages
            .chosen(asset)
            .or_else(|| self.voices.chosen(asset))
            .or_else(|| self.models.chosen(asset))
    }
}
