use avatar_assets::{Asset, AssetLocations};
use avatar_floor::floor::ServantCharacter;
use avatar_wake::character::listing::parse_listed_characters;
use avatar_wake::character::switch::ListedServantCharacter;

use crate::wake::machine::Shell;

pub(super) struct ListedCharacter {
    locations: AssetLocations,
}

impl ListedCharacter {
    pub(super) const fn new(locations: AssetLocations) -> Self {
        Self { locations }
    }

    fn listed_text(&self) -> String {
        avatar_assets::resolve(Asset::ServantCharacters, &self.locations)
            .ok()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .unwrap_or_default()
    }
}

impl ServantCharacter for ListedCharacter {
    fn show_for(&self, servant: &str) {
        let listed = parse_listed_characters(&self.listed_text());
        ListedServantCharacter::new(listed, &Shell).show_for(servant);
    }
}
