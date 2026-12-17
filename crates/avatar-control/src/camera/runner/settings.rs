use std::time::Duration;

use crate::camera::VideoDeviceSettings;

const FRAME_PORT: u16 = 8768;
const OPEN_SETTLE: Duration = Duration::from_secs(3);
const MODAL_PAUSE: Duration = Duration::from_secs(1);

#[derive(Debug, Clone)]
pub struct VirtualCameraEndpoints {
    pub devtools_port: u16,
    pub renderer_port: u16,
    pub video_device: String,
}

#[derive(Debug, Clone)]
pub struct VirtualCameraSettings {
    pub devtools_port: u16,
    pub renderer_port: String,
    pub frame_port: u16,
    pub encoder_program: String,
    pub video: VideoDeviceSettings,
    pub open_settle: Duration,
    pub modal_pause: Duration,
}

impl VirtualCameraSettings {
    #[must_use]
    pub fn from_arguments(endpoints: VirtualCameraEndpoints, arguments: &[String]) -> Self {
        Self {
            devtools_port: endpoints.devtools_port,
            renderer_port: endpoints.renderer_port.to_string(),
            frame_port: FRAME_PORT,
            encoder_program: "ffmpeg".to_owned(),
            video: video_settings(endpoints.video_device, arguments),
            open_settle: OPEN_SETTLE,
            modal_pause: MODAL_PAUSE,
        }
    }
}

fn video_settings(video_device: String, arguments: &[String]) -> VideoDeviceSettings {
    VideoDeviceSettings {
        frames_per_second: numeric_argument(arguments, "--fps", 60),
        width: numeric_argument(arguments, "--width", 1280),
        height: numeric_argument(arguments, "--height", 720),
        video_device,
    }
}

fn numeric_argument(arguments: &[String], flag: &str, fallback: u32) -> u32 {
    arguments
        .windows(2)
        .find(|pair| pair.first().is_some_and(|name| name == flag))
        .and_then(|pair| pair.get(1))
        .map_or(fallback, |value| leading_integer(value, fallback))
}

fn leading_integer<Number: std::str::FromStr>(text: &str, fallback: Number) -> Number {
    let digits: String = text
        .trim_start()
        .trim_start_matches('+')
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().unwrap_or(fallback)
}
