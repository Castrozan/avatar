use std::io::{self, Write};
use std::process::ExitCode;

use avatar_conversation::talk::cli::forwarded_from_this_machine;
use avatar_doctor::switch::store::wake_log::{RotatedWakeLog, WakeLog};
use avatar_listening::listener::capture::KNOWN_SIMILARITY;
use avatar_listening::listener::speaker_identity::RoomHearing;
use clap::Args;
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use serde_json::Value;

use crate::daemons::listener::chosen_names;
use crate::support::configuration::Configuration;
use crate::support::runtime::session_directory;
use crate::support::wake_log::log_path;
use crate::talk::TalkBoundaries;

const CUTOFF_STEP: f64 = 0.1;

#[derive(Args)]
pub(crate) struct HeardOptions {
    #[arg(long, default_value_t = 5, help = "How many minutes to look back")]
    minutes: u32,
    #[arg(long, help = "Print the untouched log lines instead")]
    raw: bool,
}

struct Happened {
    at: f64,
    line: String,
    shown: Option<String>,
    is_cut: bool,
}

fn text<'a>(record: &'a Value, key: &str) -> &'a str {
    record.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn number(record: &Value, key: &str) -> Option<f64> {
    record.get(key).and_then(Value::as_f64)
}

fn logged_at(record: &Value) -> Option<f64> {
    let moment = text(record, "timestamp").parse::<Timestamp>().ok()?;
    Some(moment.as_duration().as_secs_f64())
}

fn answer(judged: &Value) -> String {
    let choice = text(judged, "choice");
    match number(judged, "confidence") {
        Some(confidence) if !choice.is_empty() => format!("{choice} {:.0}%", confidence * 100.0),
        _ => "no answer".to_owned(),
    }
}

fn cut_line(record: &Value) -> String {
    let seconds = number(record, "seconds").unwrap_or_default();
    let part = text(record, "part");
    match (number(record, "closest"), number(record, "needed")) {
        (Some(closest), Some(needed)) => {
            format!("THROWN AWAY  {seconds:.1} s, voice match {closest:.2}, needs {needed:.2}")
        }
        (None, Some(_)) => format!("THROWN AWAY  {seconds:.1} s, no voice match"),
        _ => format!("{} CUT  {seconds:.1} s, another voice", part.to_uppercase()),
    }
}

fn heard_line(record: &Value) -> String {
    let sequence = record.get("sequence").and_then(Value::as_i64);
    let number = sequence.map_or_else(String::new, |sequence| format!("#{sequence} "));
    let speaker = match text(record, "speaker") {
        "" => "unrecognized voice",
        known => known,
    };
    format!("heard  {number}{speaker}: {}", text(record, "text"))
}

fn shown(record: &Value) -> Option<String> {
    if text(record, "decision") == "comparison" {
        let local = record.get("local").map_or_else(String::new, answer);
        return Some(format!("local model would say  {local}"));
    }
    if text(record, "decision") == "addressing" {
        let verdict = text(record, "verdict");
        return Some(format!("judged for  {}, {verdict}", answer(record)));
    }
    match text(record, "phase") {
        "cut" => Some(cut_line(record)),
        "conversation" => Some(heard_line(record)),
        "wake" if !text(record, "text").is_empty() => Some(format!(
            "overheard, no conversation: {}",
            text(record, "text")
        )),
        "delivery" => Some(format!("handed to  {}", text(record, "servant"))),
        "closing" => Some(format!("closed  {}", text(record, "reason"))),
        _ => None,
    }
}

fn happened(line: String, previous: f64) -> (f64, Happened) {
    let stamped = serde_json::from_str::<Value>(&line)
        .ok()
        .and_then(|record| logged_at(&record).map(|logged| (record, logged)));
    let Some((record, logged)) = stamped else {
        let told = line.starts_with("Told") || line.starts_with("Dropped");
        let shown = told.then(|| line.clone());
        let plain = Happened {
            at: previous,
            line,
            shown,
            is_cut: false,
        };
        return (previous, plain);
    };
    let spoken = number(&record, "started_at").or_else(|| number(&record, "speech_ended"));
    let event = Happened {
        at: spoken.unwrap_or(logged),
        shown: shown(&record),
        is_cut: text(&record, "phase") == "cut",
        line,
    };
    (logged, event)
}

fn recent(since: f64) -> io::Result<Vec<Happened>> {
    let mut events = Vec::new();
    let mut previous = 0.0;
    for line in RotatedWakeLog::at(log_path()).lines()? {
        let (logged, event) = happened(line, previous);
        previous = logged;
        if event.at >= since {
            events.push(event);
        }
    }
    events.sort_by(|one, other| one.at.total_cmp(&other.at));
    Ok(events)
}

fn clock(seconds: f64) -> String {
    let moment = SignedDuration::try_from_secs_f64(seconds)
        .and_then(Timestamp::from_duration)
        .unwrap_or_default();
    moment
        .to_zoned(TimeZone::system())
        .strftime("%H:%M:%S")
        .to_string()
}

fn settings(configuration: &Configuration, hearing: &RoomHearing, cutoff: f64) -> String {
    let names = chosen_names(hearing, &configuration.voice.listen_only_to);
    let voices = if names.is_empty() {
        "everyone".to_owned()
    } else {
        names.join(", ")
    };
    format!("Hears {voices}. Voice cutoff {cutoff:.2}, usually {KNOWN_SIMILARITY:.2}.")
}

fn remedies(cutoff: f64) -> String {
    let looser = (cutoff - CUTOFF_STEP).max(0.0);
    let stricter = (cutoff + CUTOFF_STEP).min(1.0);
    format!(
        "Your user's words missing: avatar listen to --strictness {looser:.2}\n\
         Television or others getting through: avatar listen to --strictness {stricter:.2}\n\
         Hear every voice: avatar listen to everyone\n\
         Undo: avatar listen to --configured\n\
         Each change applies within a second and ends with the conversation."
    )
}

fn answered_by_the_room(options: &HeardOptions, configuration: &Configuration) -> Option<i32> {
    let mut arguments = vec![
        "heard".to_owned(),
        "--minutes".to_owned(),
        options.minutes.to_string(),
    ];
    if options.raw {
        arguments.push("--raw".to_owned());
    }
    let mut boundaries = TalkBoundaries::on_this_machine(session_directory(), configuration);
    forwarded_from_this_machine(&mut boundaries, &arguments)
}

pub(crate) fn run(options: &HeardOptions, configuration: &Configuration) -> io::Result<ExitCode> {
    if let Some(status) = answered_by_the_room(options, configuration) {
        return Ok(ExitCode::from(u8::try_from(status).unwrap_or(1)));
    }
    let now = Timestamp::now().as_duration().as_secs_f64();
    let events = recent(now - f64::from(options.minutes) * 60.0)?;
    let mut output = io::stdout().lock();
    if options.raw {
        for event in &events {
            writeln!(output, "{}", event.line)?;
        }
        return Ok(ExitCode::SUCCESS);
    }
    let hearing = RoomHearing::chosen(&session_directory())?;
    let cutoff = hearing.strictness.unwrap_or(KNOWN_SIMILARITY);
    writeln!(output, "{}", settings(configuration, &hearing, cutoff))?;
    for event in &events {
        if let Some(shown) = &event.shown {
            writeln!(output, "{}  {shown}", clock(event.at))?;
        }
    }
    let cuts = events.iter().filter(|event| event.is_cut).count();
    writeln!(
        output,
        "{cuts} pieces cut in the last {} minutes. A cut just before or after a heard line is probably its missing half.",
        options.minutes
    )?;
    writeln!(output, "{}", remedies(cutoff))?;
    Ok(ExitCode::SUCCESS)
}
