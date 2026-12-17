use avatar_conversation::talk::cli::arguments::TalkArguments;
use clap::CommandFactory;

pub(crate) fn conversation_commands() -> String {
    let command = TalkArguments::command();
    let width = widest_name(&command);
    let lines = command
        .get_subcommands()
        .map(|subcommand| line_of(subcommand, width));
    let listed = lines.collect::<Vec<_>>().join("\n");
    format!("Conversation commands:\n{listed}")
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
