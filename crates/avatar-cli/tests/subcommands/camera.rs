use super::machine::{Machine, TestResult, text};

const ENCODER: (&str, &str) = ("ffmpeg", r#"echo started >> "${0%/*}/../log""#);

#[test]
fn a_camera_without_an_owned_browser_fails_before_any_encoder_starts() -> TestResult {
    let machine = Machine::with_tools(&[ENCODER])?;
    let output = machine.run(&["camera", "--fps", "30"])?;
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).starts_with("avatar: "));
    assert!(text(&output.stderr).contains("no endpoint"));
    assert_eq!(machine.logged(), "");
    Ok(())
}

#[cfg(target_os = "linux")]
mod owned_browser {
    use std::fs;
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::path::Path;
    use std::process::{Child, Command, Stdio};
    use std::thread;

    use super::{ENCODER, Machine, TestResult, text};

    const EMPTY_LISTING: &[u8] =
        b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n[]";

    struct RunningBrowser(Child);

    impl Drop for RunningBrowser {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    fn answer(mut stream: TcpStream) {
        let mut request = [0_u8; 4096];
        let _ = stream.read(&mut request);
        let _ = stream.write_all(EMPTY_LISTING);
    }

    fn serve_empty_listings(listener: &TcpListener) {
        while let Ok((stream, _)) = listener.accept() {
            answer(stream);
        }
    }

    fn marked_process(profile: &Path) -> std::io::Result<Child> {
        let marker = format!("--user-data-dir={}", profile.display());
        Command::new("sh")
            .args(["-c", "read line", &marker])
            .stdin(Stdio::piped())
            .spawn()
    }

    fn browser_on(machine: &Machine, port: u16) -> Result<RunningBrowser, std::io::Error> {
        let profile = machine.path(".local/share/avatar/browser");
        fs::create_dir_all(&profile)?;
        let child = marked_process(&profile)?;
        fs::write(profile.join("browser.pid"), child.id().to_string())?;
        let endpoint = format!("{port}\n/devtools/browser/test\n");
        fs::write(profile.join("DevToolsActivePort"), endpoint)?;
        Ok(RunningBrowser(child))
    }

    fn browser_without_renderer_tab(machine: &Machine) -> Result<RunningBrowser, std::io::Error> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let browser = browser_on(machine, listener.local_addr()?.port())?;
        thread::spawn(move || serve_empty_listings(&listener));
        Ok(browser)
    }

    #[test]
    fn a_browser_that_shows_no_renderer_tab_after_opening_one_is_reported() -> TestResult {
        let machine = Machine::with_tools(&[ENCODER])?;
        machine.configure(r#"{"machine": {"name": "testroom"}, "ports": {"renderer": 3999}}"#)?;
        let _browser = browser_without_renderer_tab(&machine)?;
        let output = machine.run(&["camera"])?;
        assert_eq!(output.status.code(), Some(1));
        assert!(text(&output.stderr).contains("ChatVRM tab not found"));
        assert!(text(&output.stderr).contains("port 3999"));
        assert_eq!(machine.logged(), "");
        Ok(())
    }
}
