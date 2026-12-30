mod answer;
mod emotion;
mod wave;

use std::path::PathBuf;
use std::time::Duration;

use reqwest::header::{CONTENT_TYPE, HeaderMap, HeaderValue};
use reqwest::{Client, Response, Url};
use serde_json::{Value, json};

use self::answer::Answer;
use self::emotion::delivery_for;
use crate::speech::spoken_language::SpokenLanguage;
use crate::synthesis::contract::{
    GeneratedSpeech, SpeechGenerator, SpeechRequest, SpeechSource, SynthesisError, SynthesisResult,
    voice_or,
};

pub const MODEL: &str = "eleven_v4";
const ENDPOINT: &str = "https://api.elevenlabs.io/v1/text-to-speech";
const OUTPUT_FORMAT: &str = "pcm_24000";
const KEY_HEADER: &str = "xi-api-key";
const BRAZILIAN_ACCENT: &str = "strong Brazilian Portuguese accent";
const IDLE_CONNECTION: Duration = Duration::from_secs(300);
const KEEPALIVE_PROBE: Duration = Duration::from_secs(15);
const SHORT_REQUEST_TIMEOUT_MILLISECONDS: u64 = 15_000;
const REQUEST_TIMEOUT_MILLISECONDS_PER_CHARACTER: u64 = 30;
const LONGEST_REQUEST_TIMEOUT_MILLISECONDS: u64 = 120_000;

#[must_use]
pub fn request_timeout(text: &str) -> Duration {
    let units = u64::try_from(text.encode_utf16().count()).unwrap_or(u64::MAX);
    let milliseconds = SHORT_REQUEST_TIMEOUT_MILLISECONDS
        .saturating_add(REQUEST_TIMEOUT_MILLISECONDS_PER_CHARACTER.saturating_mul(units));
    Duration::from_millis(milliseconds.min(LONGEST_REQUEST_TIMEOUT_MILLISECONDS))
}

#[derive(Debug, Clone)]
pub struct ElevenLabsSpeechGenerator {
    client: Client,
    api_key: String,
    default_voice: String,
    language: SpokenLanguage,
    output_root_directory: PathBuf,
}

impl ElevenLabsSpeechGenerator {
    pub fn new(
        api_key: &str,
        default_voice: String,
        language: SpokenLanguage,
        output_root_directory: PathBuf,
    ) -> Result<Self, SynthesisError> {
        let client = Client::builder()
            .pool_idle_timeout(IDLE_CONNECTION)
            .tcp_keepalive(KEEPALIVE_PROBE)
            .build()
            .map_err(|error| failed(&error))?;
        Ok(Self {
            client,
            api_key: api_key.to_owned(),
            default_voice,
            language,
            output_root_directory,
        })
    }

    async fn answer(&self, request: &SpeechRequest) -> Result<Answer, SynthesisError> {
        let voice = voice_or(request.voice.as_deref(), &self.default_voice);
        let response = self
            .client
            .post(address(voice)?)
            .headers(headers(&self.api_key)?)
            .timeout(request_timeout(&request.text))
            .body(self.body(request).to_string())
            .send()
            .await
            .map_err(|error| failed(&error))?;
        let spoken = accepted(response).await?.bytes().await;
        Answer::parse(&spoken.map_err(|error| failed(&error))?)
    }

    fn body(&self, request: &SpeechRequest) -> Value {
        let model = request.model.as_deref().unwrap_or(MODEL);
        let language = request.language.unwrap_or(self.language);
        json!({
            "text": directed_text(model, language, request),
            "model_id": model,
            "language_code": language_code(language),
        })
    }
}

impl SpeechGenerator for ElevenLabsSpeechGenerator {
    async fn synthesize(&self, request: SpeechRequest) -> SynthesisResult {
        let answer = self.answer(&request).await?;
        let directory = self.output_root_directory.join(&request.output_id);
        tokio::fs::create_dir_all(&directory).await?;
        let audio_path = directory.join("voice.wav");
        tokio::fs::write(&audio_path, wave::file_of(&answer.samples)?).await?;
        Ok(GeneratedSpeech {
            audio_path,
            duration_seconds: wave::duration_seconds(&answer.samples)?,
            vowels: answer.vowels(),
            source: SpeechSource::ElevenLabs,
        })
    }
}

fn headers(api_key: &str) -> Result<HeaderMap, SynthesisError> {
    let mut key = HeaderValue::from_str(api_key)
        .map_err(|_| SynthesisError::Failed("the ElevenLabs key is malformed".to_owned()))?;
    key.set_sensitive(true);
    let mut headers = HeaderMap::new();
    headers.insert(KEY_HEADER, key);
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    Ok(headers)
}

fn address(voice: &str) -> Result<Url, SynthesisError> {
    let mut address = Url::parse(ENDPOINT)
        .map_err(|error| SynthesisError::Failed(format!("ElevenLabs address: {error}")))?;
    if let Ok(mut path) = address.path_segments_mut() {
        path.extend([voice, "stream", "with-timestamps"]);
    }
    address
        .query_pairs_mut()
        .append_pair("output_format", OUTPUT_FORMAT);
    Ok(address)
}

async fn accepted(response: Response) -> Result<Response, SynthesisError> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    let reason = response.text().await.unwrap_or_default();
    Err(SynthesisError::Failed(format!(
        "ElevenLabs answered {status}: {}",
        reason.trim()
    )))
}

fn directed_text(model: &str, language: SpokenLanguage, request: &SpeechRequest) -> String {
    if model != MODEL {
        return request.text.clone();
    }
    let delivery = delivery_for(request.emotion.as_deref());
    match language {
        SpokenLanguage::PortugueseBrazil => {
            format!("[{delivery}, {BRAZILIAN_ACCENT}] {}", request.text)
        }
        SpokenLanguage::EnglishUs => format!("[{delivery}] {}", request.text),
    }
}

const fn language_code(language: SpokenLanguage) -> &'static str {
    match language {
        SpokenLanguage::PortugueseBrazil => "pt",
        SpokenLanguage::EnglishUs => "en",
    }
}

fn failed(error: &reqwest::Error) -> SynthesisError {
    let causes = std::iter::successors(std::error::Error::source(error), |cause| cause.source());
    let reason = causes.fold(error.to_string(), |reason, cause| {
        format!("{reason}: {cause}")
    });
    SynthesisError::Failed(format!("ElevenLabs failed: {reason}"))
}
