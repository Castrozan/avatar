use std::cell::{Cell, RefCell};

use avatar_floor::addressee::Addressee;
use avatar_floor::quiet::Seat;
use avatar_routing::addressing::decision::{CLOUD_FLOORS, ConfidenceFloors, LOCAL_FLOORS};
use avatar_routing::addressing::request::{HOLDER, NOBODY, QUESTION};
use avatar_routing::names::session::Session;
use avatar_wake::addressing::{
    AddressingBoundaries, DecisionUnavailable, Dictation, SessionSource,
};
use serde_json::{Value, json};

use crate::past::Past;

#[derive(Clone)]
pub struct Reply {
    pub choice: String,
    pub confidence: f64,
}

impl Reply {
    pub fn certain(choice: &str) -> Self {
        Self {
            choice: choice.to_owned(),
            confidence: 1.0,
        }
    }
}

pub struct Asked {
    pub input: Value,
    pub questions: Value,
}

impl Asked {
    pub fn choices(&self) -> Vec<&str> {
        let offered = self.questions[0]["choices"].as_array();
        offered
            .into_iter()
            .flatten()
            .filter_map(|choice| choice["value"].as_str())
            .collect()
    }
}

pub struct Room<'a> {
    past: &'a Past,
    now: Cell<f64>,
    holder: RefCell<String>,
    reply: RefCell<Reply>,
    asked: RefCell<Option<Asked>>,
}

impl<'a> Room<'a> {
    pub fn new(past: &'a Past) -> Self {
        Self {
            past,
            now: Cell::new(0.0),
            holder: RefCell::default(),
            reply: RefCell::new(Reply::certain(HOLDER)),
            asked: RefCell::default(),
        }
    }

    pub fn prepare(&self, now: f64, holder: &str, reply: Reply) {
        self.now.set(now);
        holder.clone_into(&mut self.holder.borrow_mut());
        self.reply.replace(reply);
        self.asked.take();
    }

    pub fn take_asked(&self) -> Option<Asked> {
        self.asked.take()
    }
}

impl SessionSource for Room<'_> {
    fn known_sessions(&self) -> Vec<Session> {
        let session = |name: &String| Session {
            servant: name.clone(),
            pane: name.clone(),
            host: None,
        };
        self.past.present.iter().map(session).collect()
    }

    fn refreshed_sessions(&self) -> Vec<Session> {
        self.known_sessions()
    }
}

impl AddressingBoundaries for Room<'_> {
    fn addressee(&self) -> Option<Addressee> {
        let holder = self.holder.borrow();
        Some(Addressee {
            pane: holder.clone(),
            servant: holder.clone(),
            heard_through: 0,
            host: None,
        })
    }

    fn open_seat(&self) -> Option<Seat> {
        Some(Seat::Room)
    }

    fn now(&self) -> f64 {
        self.now.get()
    }

    fn decide(&self, input: &Value, questions: &Value) -> Result<Value, DecisionUnavailable> {
        let asked = Asked {
            input: input.clone(),
            questions: questions.clone(),
        };
        let reply = self.reply.borrow();
        let choices = asked.choices();
        let wanted = reply.choice.as_str();
        let choice = [wanted, HOLDER, NOBODY]
            .into_iter()
            .find(|choice| choices.contains(choice));
        let answers = json!([{
            "name": QUESTION,
            "type": "choice",
            "choice": choice,
            "confidence": reply.confidence,
        }]);
        self.asked.replace(Some(asked));
        Ok(answers)
    }

    fn dictations(&self, since: f64, until: f64) -> Vec<Dictation> {
        self.past
            .dictations
            .iter()
            .filter(|dictation| dictation.ended > since && dictation.ended < until)
            .map(|dictation| Dictation {
                started_at: dictation.started,
                ended_at: dictation.ended,
                app: dictation.app.clone(),
                text: dictation.text.clone(),
            })
            .collect()
    }

    fn confidence_floors(&self) -> ConfidenceFloors {
        if self.past.judged_here {
            LOCAL_FLOORS
        } else {
            CLOUD_FLOORS
        }
    }

    fn report_text(&self, _: &str) {}

    fn report_record(&self, _: &Value) {}
}
