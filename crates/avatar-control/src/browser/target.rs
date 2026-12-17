use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PageTarget {
    pub id: String,
    #[serde(rename = "type")]
    pub target_type: String,
    pub url: Option<String>,
    #[serde(rename = "webSocketDebuggerUrl")]
    pub web_socket_debugger_url: Option<String>,
    #[serde(rename = "browserContextId")]
    pub browser_context_id: Option<String>,
}

impl PageTarget {
    fn is_page_containing(&self, url_fragment: &str) -> bool {
        self.target_type == "page"
            && self
                .url
                .as_deref()
                .is_some_and(|url| url.contains(url_fragment))
    }

    fn is_in_default_context(&self, other_contexts: &[String]) -> bool {
        self.browser_context_id
            .as_ref()
            .is_none_or(|context| !other_contexts.contains(context))
    }
}

#[must_use]
pub fn select_page_target<'targets>(
    targets: &'targets [PageTarget],
    url_fragment: &str,
) -> Option<&'targets PageTarget> {
    targets
        .iter()
        .find(|target| target.is_page_containing(url_fragment))
}

#[must_use]
pub fn select_default_context_page<'targets>(
    targets: &'targets [PageTarget],
    url_fragment: &str,
    other_contexts: &[String],
) -> Option<&'targets PageTarget> {
    let mut candidates = targets
        .iter()
        .filter(|target| target.is_page_containing(url_fragment));
    let first = candidates.clone().next();
    candidates
        .find(|target| target.is_in_default_context(other_contexts))
        .or(first)
}
