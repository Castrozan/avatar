use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use avatar_assets::{Asset, AssetLocations};
use avatar_listening::listener::onnx::{ModelLoadError, SileroVoiceActivity, SmartTurnModel};
use avatar_listening::mel::MelFeatures;
use avatar_listening::turn_detector::{TurnDecision, TurnFinishedJudge, TurnProbabilityModel};

use crate::support::configuration::Configuration;

fn unloadable(error: ModelLoadError) -> io::Error {
    io::Error::other(error.0)
}

pub(super) fn voice_activity_path(locations: &AssetLocations) -> io::Result<PathBuf> {
    avatar_assets::resolve(Asset::VoiceActivityModel, locations)
}

pub(super) fn load_voice_activity(path: &Path) -> io::Result<SileroVoiceActivity> {
    SileroVoiceActivity::load(path).map_err(unloadable)
}

pub(super) fn load_turn_judge(avatar: &Configuration) -> io::Result<TurnJudge> {
    let path = avatar_assets::resolve(Asset::TurnModel, &avatar.asset_locations())?;
    let model = SmartTurnModel::load(&path).map_err(unloadable)?;
    let shared = SharedTurnModel(Arc::new(Mutex::new(model)));
    let features = avatar.pieces.speech_features();
    Ok(TurnJudge(TurnDecision::new(features, shared)))
}

#[derive(Clone)]
struct SharedTurnModel(Arc<Mutex<SmartTurnModel>>);

impl TurnProbabilityModel for SharedTurnModel {
    fn probability(&mut self, features: &MelFeatures) -> f64 {
        let mut model = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        model.probability(features)
    }
}

#[derive(Clone)]
pub(super) struct TurnJudge(TurnDecision<SharedTurnModel>);

impl TurnFinishedJudge for TurnJudge {
    fn finished(&mut self, audio: &[u8]) -> bool {
        self.0.finished(audio)
    }
}
