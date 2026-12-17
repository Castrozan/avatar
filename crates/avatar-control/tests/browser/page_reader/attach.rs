use std::error::Error;
use std::time::Duration;

use avatar_control::browser::{PageReader, WebSocketDevToolsSession};
use serde_json::{Value, json};

use super::super::cdp::{Script, serve_cdp};
use super::super::support::{Recorded, TestResult, message_id, result_reply, sent};

pub(super) type Attached = Result<PageReader<WebSocketDevToolsSession>, WebSocketDevToolsSession>;

const GENEROUS: Duration = Duration::from_secs(5);

pub(super) async fn attach_with(script: Script) -> Result<(Attached, Recorded), Box<dyn Error>> {
    let server = serve_cdp(script).await?;
    let url = format!("ws://127.0.0.1:{}/devtools/page/1", server.port);
    let session = WebSocketDevToolsSession::connect(&url).await?;
    let attached = PageReader::attach(session, "meet.example", GENEROUS).await?;
    Ok((attached, server.received))
}

fn targets() -> Value {
    json!({"targetInfos": [
        {"targetId": "worker", "type": "service_worker", "url": "https://meet.example/sw.js"},
        {"targetId": "other", "type": "page", "url": "https://elsewhere.example/"},
        {"targetId": "meeting", "type": "page", "url": "https://meet.example/abc"}
    ]})
}

fn evaluation(message: &Value) -> Value {
    match message["params"]["expression"].as_str() {
        Some("broken()") => {
            json!({"exceptionDetails": {"text": "Uncaught", "exception": {"description": "ReferenceError: broken"}}})
        }
        _ => json!({"result": {"type": "string", "value": "Ada"}}),
    }
}

fn answer_meeting(message: &Value) -> Vec<String> {
    let result = match message["method"].as_str() {
        Some("Target.getTargets") => targets(),
        Some("Target.getBrowserContexts") => json!({"browserContextIds": []}),
        Some("Target.attachToTarget") => json!({"sessionId": "page-session"}),
        _ => evaluation(message),
    };
    vec![result_reply(message_id(message), result)]
}

#[tokio::test]
async fn attaches_to_the_matching_page_and_evaluates_on_its_session() -> TestResult {
    let (attached, recorded) = attach_with(answer_meeting).await?;
    let reader = attached.map_err(|_| "no page attached")?;
    assert_eq!(reader.evaluate("speaker()").await?, json!("Ada"));
    let frames = sent(&recorded);
    let expected = json!({"expression": "speaker()", "returnByValue": true, "awaitPromise": true});
    assert_eq!(
        (&frames[3]["sessionId"], &frames[3]["params"]),
        (&json!("page-session"), &expected)
    );
    Ok(())
}

#[tokio::test]
async fn browser_requests_attach_flat_to_the_first_matching_page() -> TestResult {
    let (attached, recorded) = attach_with(answer_meeting).await?;
    assert!(attached.is_ok());
    let frames = sent(&recorded);
    let attach = json!({"targetId": "meeting", "flatten": true});
    assert_eq!(
        (frames[0].get("sessionId"), &frames[2]["params"]),
        (None, &attach)
    );
    Ok(())
}

#[tokio::test]
async fn a_thrown_exception_becomes_an_error() -> TestResult {
    let (attached, _recorded) = attach_with(answer_meeting).await?;
    let reader = attached.map_err(|_| "no page attached")?;
    let outcome = reader.evaluate("broken()").await;
    assert_eq!(
        outcome.err().map(|error| error.to_string()).as_deref(),
        Some("ReferenceError: broken")
    );
    Ok(())
}

fn answer_without_meeting(message: &Value) -> Vec<String> {
    vec![result_reply(
        message_id(message),
        json!({"targetInfos": [{"targetId": "other", "type": "page", "url": "https://elsewhere.example/"}]}),
    )]
}

#[tokio::test]
async fn without_a_matching_page_the_session_is_handed_back() -> TestResult {
    let (attached, recorded) = attach_with(answer_without_meeting).await?;
    assert!(attached.is_err());
    assert_eq!(sent(&recorded).len(), 2);
    Ok(())
}
