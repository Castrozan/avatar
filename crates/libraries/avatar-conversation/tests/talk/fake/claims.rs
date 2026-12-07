use avatar_conversation::talk::TalkFailure;
use avatar_conversation::talk::ports::{RoomClaim, RoomClaims};
use serde_json::json;

use super::World;

fn claim_in(world: &mut World, pane: &str) -> RoomClaim {
    let holder = world
        .scenario_field("floor_held_by")
        .as_str()
        .map(str::to_owned);
    let Some(servant) = holder else {
        return RoomClaim::Granted;
    };
    world.stamp(json!({"call": "claim_the_room", "pane": pane, "held_by": servant}));
    RoomClaim::HeldBy(servant)
}

impl RoomClaims for World {
    fn claim_the_room(&mut self, pane: &str) -> Result<RoomClaim, TalkFailure> {
        Ok(claim_in(self, pane))
    }
}
