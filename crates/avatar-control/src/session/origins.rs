#[must_use]
pub fn page_origins(port: &str) -> [String; 2] {
    [
        format!("http://localhost:{port}"),
        format!("http://127.0.0.1:{port}"),
    ]
}

#[must_use]
pub fn control_origins(renderer_port: &str) -> Vec<String> {
    page_origins(renderer_port).to_vec()
}
