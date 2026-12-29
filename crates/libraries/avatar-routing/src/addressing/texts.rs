pub const SPEECH: &str = "Every utterance is a speech-to-text transcript of the person, so names and words may be misheard.";

pub const QUESTION_INSTRUCTIONS: &str = "Whom does the person speak to in their latest utterance, the last message, expecting that agent to answer or act right now? An agent counts only when the person turns to it and calls it by name as the one they are talking to. Hearing a name does not make its agent the addressee: mentioning or talking about an agent, asking someone to tell, ask, contact or write to an agent, doing something for or about an agent, quoting or singing its name, or repeating the name while discussing names all leave that agent out. The person also speaks to things these agents never hear: dictation apps they hold a key to talk into, calls and meetings, and people in the room. That speech is meant for nobody here even when it calls an agent by name. The observations say when it is likely: a key held down while speaking, or earlier lines that read like dictation or a talk with someone else. A line with no name that goes on with what such an earlier line started is meant for the same place. Made-up examples with an agent named Ava: \"Ugh, why does this never work. Hey Ava, can you hear me?\" calls Ava, since a complaint before a greeting and the name is still a call; \"Can you pass me the charger?\" is for a person, since no agent has hands; \"Ask Ava to check the build\" does not call Ava; a key held while saying \"write a commit message for this\" is dictation, meant for nobody.";

pub const NOBODY_DESCRIPTION: &str = "The speech is not directed at any agent here: dictation into another app, a call or meeting, talking to another person, singing, thinking aloud, or reading aloud.";

const OBSERVATIONS_HEADING: &str = "Observed while the person said the latest line:";

#[must_use]
pub fn developer_context(holder: Option<&str>, listed_candidates: &str) -> String {
    match holder {
        None => format!(
            "A room microphone hears a person near voice-activated AI agents named {listed_candidates}. Nobody is in a conversation with them yet; an agent wakes only when the person turns to it to start talking with it, usually in a line that opens or closes with its name. {SPEECH} Earlier lines are what the microphone heard just before, oldest first."
        ),
        Some(holder) => format!(
            "A person is talking by voice with an AI agent named {holder}.{} Not every line is for {holder}: the person may stop to dictate into another app, take a call or talk to someone in the room. {holder} lives in a computer and has no body, so a request for physical help, such as passing, holding or fetching an object, is meant for a person in the room. {SPEECH}",
            other_agents(listed_candidates)
        ),
    }
}

fn other_agents(listed_candidates: &str) -> String {
    if listed_candidates.is_empty() {
        String::new()
    } else {
        format!(
            " Other live AI agents named {listed_candidates} can take over the conversation when the person turns to address them."
        )
    }
}

#[must_use]
pub fn observations_message(observations: &[String]) -> Option<String> {
    (!observations.is_empty()).then(|| {
        observations
            .iter()
            .fold(OBSERVATIONS_HEADING.to_owned(), |message, observation| {
                format!("{message}\n- {observation}")
            })
    })
}

#[must_use]
pub fn holder_description(holder: &str) -> String {
    format!(
        "The person keeps talking to {holder}, the agent already in the conversation, including when other agents are only mentioned, talked about, or to be contacted through {holder}."
    )
}

#[must_use]
pub fn candidate_description(name: &str) -> String {
    format!(
        "The person calls {name} by name to talk to {name} now, so {name} should answer; not when {name} is only the topic, someone to be told, asked or written to, or a name being sung or discussed."
    )
}
