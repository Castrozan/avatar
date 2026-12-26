use super::request::HexDiscovery;
use crate::http::{HttpMethod, HttpRequest};
use std::time::Duration;

const HEX_HOST: &str = "127.0.0.1";
const REQUEST_TIMEOUT: Duration = Duration::from_mins(1);

pub(super) struct HexCall<'call> {
    method: HttpMethod,
    path: &'call str,
    content_type: &'static str,
    body: Option<Vec<u8>>,
}

impl<'call> HexCall<'call> {
    pub(super) const fn reading(path: &'call str) -> Self {
        Self {
            method: HttpMethod::Get,
            path,
            content_type: "audio/wav",
            body: None,
        }
    }

    pub(super) const fn sending_audio(path: &'call str, wav: Vec<u8>) -> Self {
        Self {
            method: HttpMethod::Post,
            path,
            content_type: "audio/wav",
            body: Some(wav),
        }
    }

    pub(super) const fn sending_json(path: &'call str, json: Vec<u8>) -> Self {
        Self {
            method: HttpMethod::Post,
            path,
            content_type: "application/json",
            body: Some(json),
        }
    }

    pub(super) fn request_to(self, discovery: &HexDiscovery) -> HttpRequest {
        HttpRequest {
            method: self.method,
            url: format!("http://{HEX_HOST}:{}{}", discovery.port, self.path),
            headers: headers_for(discovery, self.content_type),
            body: self.body,
            timeout: REQUEST_TIMEOUT,
        }
    }
}

fn headers_for(discovery: &HexDiscovery, content_type: &str) -> Vec<(String, String)> {
    let bearer = format!("Bearer {}", discovery.token);
    vec![
        ("Authorization".to_owned(), bearer),
        ("Content-Type".to_owned(), content_type.to_owned()),
    ]
}
