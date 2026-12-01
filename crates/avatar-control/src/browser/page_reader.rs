use std::time::Duration;

use serde_json::{Value, json};

use super::{BrowserError, DevToolsSession, PageTarget, select_page_target};

pub struct PageReader<Session> {
    session: Session,
    target_session_id: String,
    timeout: Duration,
}

impl<Session: DevToolsSession> PageReader<Session> {
    pub async fn attach(
        session: Session,
        url_fragment: &str,
        timeout: Duration,
    ) -> Result<Result<Self, Session>, BrowserError> {
        match find_page(&session, url_fragment, timeout).await? {
            Some(target_identifier) => Self::attached(session, &target_identifier, timeout)
                .await
                .map(Ok),
            None => Ok(Err(session)),
        }
    }

    pub async fn evaluate(&self, expression: &str) -> Result<Value, BrowserError> {
        let params =
            json!({ "expression": expression, "returnByValue": true, "awaitPromise": true });
        let answer = self.send_to_page("Runtime.evaluate", params).await?;
        evaluation_value(&answer)
    }

    async fn attached(
        session: Session,
        target_identifier: &str,
        timeout: Duration,
    ) -> Result<Self, BrowserError> {
        let target_session_id = attach_to(&session, target_identifier, timeout).await?;
        Ok(Self {
            session,
            target_session_id,
            timeout,
        })
    }

    async fn send_to_page(&self, method: &str, params: Value) -> Result<Value, BrowserError> {
        let target = &self.target_session_id;
        self.session
            .send_to_target_and_await_result(target, method, params, self.timeout)
            .await
    }
}

async fn find_page(
    session: &impl DevToolsSession,
    url_fragment: &str,
    timeout: Duration,
) -> Result<Option<String>, BrowserError> {
    let listed = session
        .send_and_await_result("Target.getTargets", json!({}), timeout)
        .await?;
    let targets = page_targets(&listed);
    Ok(select_page_target(&targets, url_fragment).map(|target| target.id.clone()))
}

async fn attach_to(
    session: &impl DevToolsSession,
    target_identifier: &str,
    timeout: Duration,
) -> Result<String, BrowserError> {
    let params = json!({ "targetId": target_identifier, "flatten": true });
    let attached = session
        .send_and_await_result("Target.attachToTarget", params, timeout)
        .await?;
    Ok(text_field(&attached, "sessionId"))
}

fn page_targets(listed: &Value) -> Vec<PageTarget> {
    let infos = listed["targetInfos"].as_array().into_iter().flatten();
    infos.map(page_target).collect()
}

fn page_target(info: &Value) -> PageTarget {
    PageTarget {
        id: text_field(info, "targetId"),
        target_type: text_field(info, "type"),
        url: info["url"].as_str().map(str::to_owned),
        web_socket_debugger_url: None,
    }
}

fn text_field(value: &Value, field: &str) -> String {
    value[field].as_str().unwrap_or_default().to_owned()
}

fn evaluation_value(answer: &Value) -> Result<Value, BrowserError> {
    match answer.get("exceptionDetails") {
        Some(details) => Err(BrowserError::Protocol {
            message: exception_message(details),
        }),
        None => Ok(answer["result"]["value"].clone()),
    }
}

fn exception_message(details: &Value) -> String {
    details["exception"]["description"]
        .as_str()
        .or_else(|| details["text"].as_str())
        .unwrap_or("page script failed")
        .to_owned()
}
