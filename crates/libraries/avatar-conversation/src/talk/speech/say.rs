use avatar_floor::quiet::Seat;

use super::spoken::{CompletedSpeech, spoken, spoken_in_turn};
use super::{SPEECH_TIMEOUT_SECONDS, UNHEARD_EXIT_STATUS};
use crate::talk::cli::arguments::SpeechArguments;
use crate::talk::failure::TalkFailure;
use crate::talk::ports::exec::run_checked;
use crate::talk::ports::{Boundaries, Console};
use crate::talk::state::discord_bots::bot_of_this_pane;
use crate::talk::state::seat::{current, speech_output_through};
use crate::voice_turns::{SpeechRequest, speech_command};

fn request_of(speech: &SpeechArguments) -> SpeechRequest {
    SpeechRequest {
        text: speech.text.clone(),
        emotion: speech.emotion.clone(),
        voice: speech.voice.clone(),
    }
}

pub fn speech_argv(
    boundary: &mut impl Boundaries,
    speech: &SpeechArguments,
) -> Result<Vec<String>, TalkFailure> {
    let seat = current(boundary)?;
    let bot = bot_of_this_pane(boundary);
    let output = speech_output_through(seat, bot.as_deref());
    Ok(speech_command(&request_of(speech), &output))
}

pub fn print_completed(console: &mut impl Console, completed: &CompletedSpeech) -> i32 {
    console.print_out(&completed.stdout);
    let Some(complaint) = completed.complaint() else {
        if completed.status != 0 {
            console.print_err(&completed.stderr);
        }
        return completed.status;
    };
    console.print_err(&format!("{}\n", complaint));
    UNHEARD_EXIT_STATUS
}

pub fn say(boundary: &mut impl Boundaries, speech: &SpeechArguments) -> Result<i32, TalkFailure> {
    let argv = speech_argv(boundary, speech)?;
    let invoked = boundary.wall();
    let completed = spoken(boundary, argv, invoked)?;
    Ok(print_completed(boundary, &completed))
}

pub fn reply(boundary: &mut impl Boundaries, speech: &SpeechArguments) -> Result<i32, TalkFailure> {
    let argv = speech_argv(boundary, speech)?;
    let completed = spoken_in_turn(boundary, argv)?;
    Ok(print_completed(boundary, &completed))
}

pub fn speak_on_seat(
    boundary: &mut impl Boundaries,
    text: &str,
    seat: Seat,
) -> Result<(), TalkFailure> {
    let request = SpeechRequest {
        text: text.to_owned(),
        emotion: "neutral".to_owned(),
        voice: None,
    };
    let bot = bot_of_this_pane(boundary);
    let output = speech_output_through(seat, bot.as_deref());
    let argv = speech_command(&request, &output);
    run_checked(boundary, &argv, Some(SPEECH_TIMEOUT_SECONDS)).map(|_| ())
}
