use crate::game::Game;
use crate::protocol::Action;

const LONGEST_TEXT: usize = 12_000;

fn shortened(text: &str) -> String {
    match text.char_indices().nth(LONGEST_TEXT) {
        Some((end, _)) => format!("{} [cut]", &text[..end]),
        None => text.to_owned(),
    }
}

fn described(action: &Action) -> String {
    let takes = match &action.schema {
        Some(schema) if schema.as_object().is_some_and(|fields| !fields.is_empty()) => {
            format!(" Takes JSON matching {schema}")
        }
        _ => String::new(),
    };
    format!("- {}: {}{takes}", action.name, action.description)
}

fn offered(game: &mut Game) -> String {
    let choices: Vec<Action> = game.choices().into_iter().cloned().collect();
    let names: Vec<&str> = choices.iter().map(|action| action.name.as_str()).collect();
    let mut lines = vec![format!("Actions: {}", names.join(", "))];
    for action in &choices {
        if game.told_actions.get(&action.name) != Some(action) {
            lines.push(described(action));
            game.told_actions.insert(action.name.clone(), action.clone());
        }
    }
    lines.join("\n")
}

fn asked(game: &mut Game) -> Option<String> {
    let turn = game.turn.as_mut()?;
    turn.told = true;
    let manner = if turn.force.silent {
        "Your move, without a comment"
    } else {
        "Your move"
    };
    let state = turn.force.state.as_deref().unwrap_or_default();
    Some(format!("{manner}: {}\n{state}", turn.force.query))
}

pub(crate) fn news_of(game: &mut Game) -> String {
    let mut parts = std::mem::take(&mut game.context);
    game.chatter = false;
    parts.extend(asked(game));
    let told = format!("[game {}] {}", game.name, parts.join("\n"));
    format!("{}\n{}", shortened(told.trim_end()), offered(game))
}
