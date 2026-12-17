use serde_json::{Value, json};

use super::super::support::{TestResult, message_id, result_reply, sent};
use super::attach::attach_with;

fn answer_with_a_private_meeting_first(message: &Value) -> Vec<String> {
    let result = match message["method"].as_str() {
        Some("Target.getTargets") => json!({"targetInfos": [
            {"targetId": "private", "type": "page", "url": "https://meet.example/abc", "browserContextId": "incognito"},
            {"targetId": "host", "type": "page", "url": "https://meet.example/abc", "browserContextId": "default"}
        ]}),
        Some("Target.getBrowserContexts") => json!({"browserContextIds": ["incognito"]}),
        _ => json!({"sessionId": "page-session"}),
    };
    vec![result_reply(message_id(message), result)]
}

#[tokio::test]
async fn the_page_of_the_default_context_is_attached_before_a_private_one() -> TestResult {
    let (attached, recorded) = attach_with(answer_with_a_private_meeting_first).await?;
    assert!(attached.is_ok());
    let attach = json!({"targetId": "host", "flatten": true});
    assert_eq!(sent(&recorded)[2]["params"], attach);
    Ok(())
}
