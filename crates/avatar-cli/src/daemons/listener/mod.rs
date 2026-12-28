mod attention;
mod hearing;
mod identity;
mod kit;
mod meeting_audio;
pub(crate) mod models;
mod notes;
mod serve;
mod transcriber;

pub(crate) use attention::{chosen_names, listened_profiles};
pub(crate) use identity::voice_profiles;
pub(crate) use serve::run;
