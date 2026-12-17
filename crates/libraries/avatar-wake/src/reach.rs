pub trait CommandRunner {
    fn stdout_of(&self, command: &[String], timeout_seconds: u64) -> Option<String>;
}
