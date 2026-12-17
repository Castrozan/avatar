use avatar_control::camera::{VirtualCameraEndpoints, VirtualCameraSettings};
use serde_json::Value;

use super::support::TestResult;

const FIXTURE: &str = include_str!("fixtures/camera_settings.json");

fn texts(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item.as_str().map(str::to_owned))
        .collect()
}

fn port_of(value: &Value) -> u16 {
    value
        .as_u64()
        .and_then(|number| u16::try_from(number).ok())
        .unwrap_or_default()
}

fn endpoints(value: &Value) -> VirtualCameraEndpoints {
    VirtualCameraEndpoints {
        devtools_port: port_of(&value["devtools_port"]),
        renderer_port: port_of(&value["renderer_port"]),
        video_device: value["video_device"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
    }
}

fn expected(case: &Value, key: &str, fallback: u64) -> u64 {
    match case["nan"][key] {
        Value::Bool(true) => fallback,
        _ => case["result"][key].as_u64().unwrap_or(fallback),
    }
}

fn found(settings: &VirtualCameraSettings) -> [u64; 4] {
    [
        u64::from(settings.devtools_port),
        u64::from(settings.video.frames_per_second),
        u64::from(settings.video.width),
        u64::from(settings.video.height),
    ]
}

fn wanted(case: &Value) -> [u64; 4] {
    [
        expected(case, "devtools_port", 9222),
        expected(case, "FPS", 60),
        expected(case, "WIDTH", 1280),
        expected(case, "HEIGHT", 720),
    ]
}

fn check_case(case: &Value) {
    let settings =
        VirtualCameraSettings::from_arguments(endpoints(&case["endpoints"]), &texts(&case["argv"]));
    assert_eq!(found(&settings), wanted(case), "{case}");
    assert_eq!(
        case["result"]["video_device"],
        settings.video.video_device.as_str()
    );
    assert_eq!(case["result"]["RENDERER"], settings.renderer_port.as_str());
}

#[test]
fn settings_follow_the_virtual_camera_script_configuration() -> TestResult {
    let cases: Vec<Value> = serde_json::from_str(FIXTURE)?;
    cases.iter().for_each(check_case);
    Ok(())
}
