use std::collections::BTreeMap;

use serde_json::Value;
use tokio::sync::{mpsc::UnboundedSender, oneshot};

use crate::game::{Game, Waiting};
use crate::protocol::{self, Outcome, Said};
use crate::telling::news_of;

pub(crate) type Seat = u64;

#[derive(Default)]
pub(crate) struct Table {
    games: BTreeMap<Seat, Game>,
    farewells: Vec<String>,
    seats: Seat,
    actions: u64,
}

pub(crate) struct Move {
    pub(crate) game: Option<String>,
    pub(crate) name: String,
    pub(crate) data: Option<String>,
}

impl Table {
    pub(crate) fn sit(&mut self, outbound: UnboundedSender<String>) -> Seat {
        self.seats += 1;
        self.games.insert(self.seats, Game::new(outbound));
        self.seats
    }

    pub(crate) fn leave(&mut self, seat: Seat) {
        if let Some(game) = self.games.remove(&seat)
            && !game.name.is_empty()
        {
            self.farewells.push(format!("[game {}] It closed.", game.name));
        }
    }

    pub(crate) fn hear(&mut self, seat: Seat, name: String, said: Said) {
        if let Some(game) = self.games.get_mut(&seat) {
            if !name.is_empty() {
                game.name = name;
            }
            game.hear(said);
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.games.is_empty()
    }

    pub(crate) fn its_turn(&self) -> bool {
        self.games.values().any(Game::its_turn)
    }

    pub(crate) fn has_chatter(&self) -> bool {
        self.games.values().any(|game| game.chatter)
    }

    pub(crate) fn news(&mut self) -> Option<String> {
        let mut told = std::mem::take(&mut self.farewells);
        for game in self.games.values_mut() {
            if game.its_turn() || game.chatter {
                told.push(news_of(game));
            }
        }
        (!told.is_empty()).then(|| told.join("\n\n"))
    }

    pub(crate) fn status(&self) -> String {
        if self.games.is_empty() {
            return "No game is connected.".to_owned();
        }
        let line = |game: &Game| {
            let names: Vec<&str> = game.actions.keys().map(String::as_str).collect();
            let turn = match &game.turn {
                Some(turn) => format!("waiting for you: {}", turn.force.query),
                None => "not waiting for you".to_owned(),
            };
            format!("[game {}] {turn}\nActions: {}", game.name, names.join(", "))
        };
        let lines: Vec<String> = self.games.values().map(line).collect();
        lines.join("\n\n")
    }

    fn game_for(&mut self, wanted: &Move) -> Result<&mut Game, String> {
        let named = |game: &Game| {
            let asked = wanted.game.as_deref();
            asked.is_none_or(|asked| game.name.eq_ignore_ascii_case(asked))
        };
        let offering = self
            .games
            .iter()
            .filter(|(_, game)| named(game) && game.actions.contains_key(&wanted.name))
            .max_by_key(|(_, game)| game.turn.is_some())
            .map(|(seat, _)| *seat);
        match offering {
            Some(seat) => Ok(self.games.get_mut(&seat).expect("the seat was just found")),
            None => Err(format!(
                "No connected game offers the action {}.\n{}",
                wanted.name,
                self.status()
            )),
        }
    }

    pub(crate) fn act(&mut self, wanted: &Move) -> Result<oneshot::Receiver<Outcome>, String> {
        if let Some(data) = &wanted.data {
            serde_json::from_str::<Value>(data)
                .map_err(|error| format!("The action's data is not JSON: {error}"))?;
        }
        self.actions += 1;
        let identifier = format!("action-{}", self.actions);
        let game = self.game_for(wanted)?;
        let choices: Vec<&str> = game.choices().iter().map(|it| it.name.as_str()).collect();
        if !choices.contains(&wanted.name.as_str()) {
            return Err(format!(
                "{} waits for one of: {}",
                game.name,
                choices.join(", ")
            ));
        }
        let (answer, answered) = oneshot::channel();
        let serial = game.turn.as_ref().map(|turn| turn.serial);
        game.waiting
            .insert(identifier.clone(), Waiting { answer, serial });
        let message = protocol::action(&identifier, &wanted.name, wanted.data.as_deref());
        game.outbound
            .send(message)
            .map_err(|_| format!("{} just closed.", game.name))?;
        Ok(answered)
    }

    pub(crate) fn finish_speaking(&self) {
        for game in self.games.values() {
            let _ = game.outbound.send(protocol::speech_finished());
        }
    }
}
