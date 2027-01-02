use avatar_routing::hearing::wake_phrase::WakeMatch;
use avatar_routing::names::session::Session;

use super::super::boundaries::{SpokenLine, WakeEffects};
use super::super::failure::Boundary;
use super::super::records::{Delivery, report_delivery};
use super::setting::{Setting, spoken_prompt};

pub(in crate::listener) fn handed_the_prompt_at(
    effects: &dyn WakeEffects,
    (pane, host): (&str, Option<&str>),
    text: &str,
) -> Boundary<&'static str> {
    if effects.prompt_now(pane, text, host)? {
        return Ok("prompt");
    }
    effects.notify_at_idle(pane, text, host)?;
    Ok("notify")
}

fn handed_the_prompt(
    effects: &dyn WakeEffects,
    session: &Session,
    text: &str,
) -> Boundary<&'static str> {
    handed_the_prompt_at(effects, (&session.pane, session.host.as_deref()), text)
}

pub(in crate::listener) struct Dispatch<'a> {
    pub(in crate::listener) dry_run: bool,
    pub(in crate::listener) matched: &'a WakeMatch,
    pub(in crate::listener) setting: Setting,
    pub(in crate::listener) sequence: Option<i64>,
    pub(in crate::listener) ordinary: bool,
}

impl Dispatch<'_> {
    fn target(&self) -> String {
        let session = &self.matched.session;
        format!("{} at {}", session.servant, session.pane)
    }

    fn prompt(&self, effects: &dyn WakeEffects) -> String {
        if self.ordinary {
            let session = &self.matched.session;
            return format!("[voice] [to: {}] {}", session.servant, self.matched.message);
        }
        let room = effects.room_name().unwrap_or_default();
        spoken_prompt(
            &self.matched.message,
            self.setting,
            &self.matched.session,
            &room,
        )
    }

    fn delivery<'a>(&'a self, delivered: &'a str, seconds: f64) -> Delivery<'a> {
        let session = &self.matched.session;
        Delivery {
            setting: self.setting,
            sequence: self.sequence,
            servant: &session.servant,
            pane: &session.pane,
            host: session.host.as_deref(),
            delivered,
            seconds,
        }
    }
}

fn announced(effects: &dyn WakeEffects, dispatch: &Dispatch) -> bool {
    let target = dispatch.target();
    if dispatch.dry_run {
        effects.report(&format!(
            "would wake {target}: {}",
            dispatch.matched.message
        ));
        return false;
    }
    effects.report(&format!("wake {target}"));
    true
}

pub(in crate::listener) fn hand_over(effects: &dyn WakeEffects, dispatch: &Dispatch) {
    if !announced(effects, dispatch) {
        return;
    }
    let session = &dispatch.matched.session;
    effects.hand_over(SpokenLine {
        pane: session.pane.clone(),
        host: session.host.clone(),
        servant: session.servant.clone(),
        text: dispatch.prompt(effects),
        purpose: dispatch.setting.purpose_name(),
        sequence: dispatch.sequence,
    });
}

pub(in crate::listener) fn deliver(
    effects: &dyn WakeEffects,
    dispatch: &Dispatch,
) -> Boundary<bool> {
    if !announced(effects, dispatch) {
        return Ok(false);
    }
    send(effects, dispatch).map(|()| true)
}

fn send(effects: &dyn WakeEffects, dispatch: &Dispatch) -> Boundary<()> {
    let text = dispatch.prompt(effects);
    let sent = effects.now();
    let delivered = handed_the_prompt(effects, &dispatch.matched.session, &text)?;
    let seconds = effects.now() - sent;
    report_delivery(effects, &dispatch.delivery(delivered, seconds));
    Ok(())
}
