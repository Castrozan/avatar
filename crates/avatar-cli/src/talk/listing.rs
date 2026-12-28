use avatar_conversation::talk::cli::arguments::TalkArguments;
use clap::CommandFactory;

const WAYS_TO_USE_IT: &str = "\
Talk: open, then ask TEXT EMOTION once per turn, then close. ask and say exit 1 when the text was withheld or cut off,
and print what was said and heard.

Join a meeting: start, then listen start, with AvatarMicrophone and Avatar Cam chosen in the meeting app, or BlackHole
and OBS Virtual Camera on a Mac. Hear it with listen follow --match NAME, speak with command speak, end with stop.

Only record: meeting start, then read it with transcript --meeting latest.

A call runs on the machine that opened it. AVATAR_ROOM=MACHINE before a command runs it on another one. When something
fails, run doctor.";

pub(crate) fn conversation_commands() -> String {
    let command = TalkArguments::command();
    let width = widest_name(&command);
    let lines = command
        .get_subcommands()
        .map(|subcommand| line_of(subcommand, width));
    let listed = lines.collect::<Vec<_>>().join("\n");
    format!("Conversation commands:\n{listed}\n\n{WAYS_TO_USE_IT}")
}

fn widest_name(command: &clap::Command) -> usize {
    let names = command.get_subcommands().map(clap::Command::get_name);
    names.map(str::len).max().unwrap_or_default()
}

fn line_of(subcommand: &clap::Command, width: usize) -> String {
    let about = subcommand.get_about().map(ToString::to_string);
    let name = subcommand.get_name();
    format!("  {name:<width$}  {}", about.unwrap_or_default())
}
