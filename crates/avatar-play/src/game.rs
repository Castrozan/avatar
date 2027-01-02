use std::collections::{BTreeMap, HashMap};

use tokio::sync::{mpsc::UnboundedSender, oneshot};

use crate::protocol::{Action, Force, Outcome, Said};

const KEPT_CONTEXT: usize = 40;
const NEVER: &str = "never";

pub(crate) struct Turn {
    pub(crate) force: Force,
    pub(crate) serial: u64,
    pub(crate) told: bool,
}

pub(crate) struct Waiting {
    pub(crate) answer: oneshot::Sender<Outcome>,
    pub(crate) serial: Option<u64>,
}

pub(crate) struct Game {
    pub(crate) name: String,
    pub(crate) outbound: UnboundedSender<String>,
    pub(crate) actions: BTreeMap<String, Action>,
    pub(crate) told_actions: BTreeMap<String, Action>,
    pub(crate) context: Vec<String>,
    pub(crate) chatter: bool,
    pub(crate) turn: Option<Turn>,
    pub(crate) waiting: HashMap<String, Waiting>,
    turns: u64,
}

impl Game {
    pub(crate) fn new(outbound: UnboundedSender<String>) -> Self {
        Self {
            name: String::new(),
            outbound,
            actions: BTreeMap::new(),
            told_actions: BTreeMap::new(),
            context: Vec::new(),
            chatter: false,
            turn: None,
            waiting: HashMap::new(),
            turns: 0,
        }
    }

    pub(crate) fn hear(&mut self, said: Said) {
        match said {
            Said::Startup => self.start_over(),
            Said::Context { message, silent } => self.note(message, !silent),
            Said::Register { actions } => self.register(actions),
            Said::Unregister { action_names } => self.unregister(&action_names),
            Said::Force(force) => self.force(force),
            Said::Result(outcome) => self.settle(outcome),
            Said::SpeechStarted(line) => {
                let spoken = line.text.unwrap_or_else(|| "(speaking)".to_owned());
                let answerable = line.reply.as_deref() != Some(NEVER);
                self.note(format!("{}: {spoken}", line.speaker), answerable);
            }
            Said::SpeechEnded => {}
        }
    }

    fn start_over(&mut self) {
        self.actions.clear();
        self.told_actions.clear();
        self.turn = None;
    }

    fn note(&mut self, message: String, answerable: bool) {
        self.context.push(message);
        let excess = self.context.len().saturating_sub(KEPT_CONTEXT);
        self.context.drain(..excess);
        self.chatter |= answerable;
    }

    fn register(&mut self, actions: Vec<Action>) {
        for action in actions {
            self.actions.insert(action.name.clone(), action);
        }
    }

    fn unregister(&mut self, names: &[String]) {
        for name in names {
            self.actions.remove(name);
        }
        let void = |turn: &Turn| {
            let mut wanted = turn.force.action_names.iter();
            !wanted.any(|name| self.actions.contains_key(name))
        };
        if self.turn.as_ref().is_some_and(void) {
            self.turn = None;
        }
    }

    fn force(&mut self, force: Force) {
        self.turns += 1;
        self.turn = Some(Turn {
            force,
            serial: self.turns,
            told: false,
        });
    }

    fn settle(&mut self, outcome: Outcome) {
        let Some(waiting) = self.waiting.remove(&outcome.id) else {
            return;
        };
        let current = self.turn.as_ref().map(|turn| turn.serial);
        if outcome.success && waiting.serial.is_some() && waiting.serial == current {
            self.turn = None;
        }
        let _ = waiting.answer.send(outcome);
    }

    pub(crate) fn choices(&self) -> Vec<&Action> {
        match &self.turn {
            Some(turn) => self
                .actions
                .values()
                .filter(|action| turn.force.action_names.contains(&action.name))
                .collect(),
            None => self.actions.values().collect(),
        }
    }

    pub(crate) fn its_turn(&self) -> bool {
        self.turn.as_ref().is_some_and(|turn| !turn.told)
    }
}
