use std::time::Duration;

use serde_json::{Value, json};

use super::evaluation::evaluation_value;
use super::{BrowserError, DevToolsSession, PageTarget, select_default_context_page};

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
    let other_contexts = other_browser_contexts(session, timeout).await?;
    let chosen = select_default_context_page(&targets, url_fragment, &other_contexts);
    Ok(chosen.map(|target| target.id.clone()))
}

async fn other_browser_contexts(
    session: &impl DevToolsSession,
    timeout: Duration,
) -> Result<Vec<String>, BrowserError> {
    let listed = session
        .send_and_await_result("Target.getBrowserContexts", json!({}), timeout)
        .await?;
    let contexts = listed["browserContextIds"].as_array().into_iter().flatten();
    Ok(contexts
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect())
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
        browser_context_id: info["browserContextId"].as_str().map(str::to_owned),
    }
}

fn text_field(value: &Value, field: &str) -> String {
    value[field].as_str().unwrap_or_default().to_owned()
}
