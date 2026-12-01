//! The keeper with a browser that is one: Chrome or Chromium without a
//! window, spoken to over the pipe the keeper speaks to a kiosk's
//! browser over. The status page stands until the page's machine
//! listens, the page is shown once it does, and the keeping ends when
//! the browser is gone.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::{Duration, Instant};

use evo_usher_screen::{
    keep, reach, status_page, Browser, Config, Machine, Shown,
};

/// The browser the test runs: the one `USHER_BROWSER` names, or the
/// first of the usual ones on the path, as the tests of the face take
/// it.
fn program() -> Option<PathBuf> {
    if let Some(named) = std::env::var_os("USHER_BROWSER") {
        return Some(PathBuf::from(named));
    }
    let path = std::env::var_os("PATH")?;
    for name in [
        "google-chrome",
        "google-chrome-stable",
        "chromium",
        "chromium-browser",
    ] {
        for dir in std::env::split_paths(&path) {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Wait for a line of the keeper's that says `what`.
fn said(lines: &Receiver<String>, what: &str, heard: &mut Vec<String>) {
    let until = Instant::now() + Duration::from_secs(60);
    loop {
        let left = until.saturating_duration_since(Instant::now());
        match lines.recv_timeout(left) {
            Ok(line) => {
                let found = line.contains(what);
                heard.push(line);
                if found {
                    return;
                }
            }
            Err(_) => panic!("the keeper never said \"{what}\": {heard:?}"),
        }
    }
}

#[test]
fn a_browser_is_kept_on_a_page_from_before_it_listens_until_it_is_gone() {
    let Some(program) = program() else {
        assert!(
            std::env::var_os("CI").is_none(),
            "no Chrome or Chromium is here to keep on a page"
        );
        eprintln!(
            "skipped: no Chrome or Chromium is here; name one in \
             USHER_BROWSER"
        );
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let page = dir.path().join("status.html");
    std::fs::write(&page, status_page()).unwrap();
    let status = format!("file://{}", page.display());

    // A port of this machine that nothing listens on yet.
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let address = format!("http://127.0.0.1:{port}/");
    let (config, wrong) = Config::read(|name| {
        (name == "STATION_SCREEN_URL").then(|| address.clone())
    });
    assert!(wrong.is_empty(), "{wrong:?}");

    let with: Vec<String> = [
        "--headless=new",
        "--remote-debugging-pipe",
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-gpu",
        "--disable-dev-shm-usage",
        // The pages are this test's own, from this machine.
        "--no-sandbox",
        "--no-proxy-server",
        "--password-store=basic",
        "--use-mock-keychain",
        "--disable-background-networking",
        "--disable-component-update",
        "--disable-sync",
        "--disable-extensions",
        "--disable-default-apps",
        "--metrics-recording-only",
        "--mute-audio",
    ]
    .iter()
    .map(|flag| flag.to_string())
    .chain([
        format!("--user-data-dir={}", dir.path().join("profile").display()),
        status.clone(),
    ])
    .collect();
    let mut browser =
        Browser::start(&program, &with).expect("the browser starts");
    let id = browser.id();

    // The keeper, with what it says handed on.
    let (says, lines) = channel();
    let keeping = {
        let status = status.clone();
        std::thread::spawn(move || {
            let ended = keep(
                &mut browser,
                &config,
                &wrong,
                &status,
                &reach,
                &|| Machine {
                    name: "lobby".to_string(),
                    addresses: "192.0.2.20".to_string(),
                },
                &mut |line| {
                    let _ = says.send(line);
                },
            );
            // What the screen stands on when the keeping ends cannot be
            // asked: the browser is gone.
            assert!(browser.stands().is_err());
            ended
        })
    };
    let mut heard = Vec::new();

    // Nothing listens: the keeper waits, and says why.
    said(
        &lines,
        &format!("waiting for {address}: refused"),
        &mut heard,
    );

    // The page's machine listens: the page is shown, and was asked for.
    let asked = Arc::new(AtomicU32::new(0));
    let listener = TcpListener::bind(("127.0.0.1", port))
        .expect("the port that was free is free");
    {
        let asked = Arc::clone(&asked);
        std::thread::spawn(move || {
            for mut line in listener.incoming().flatten() {
                let mut read = [0u8; 4096];
                let got = line.read(&mut read).unwrap_or(0);
                // A try to reach the page asks nothing; the browser
                // asks for the page.
                if got == 0 {
                    continue;
                }
                asked.fetch_add(1, Ordering::SeqCst);
                let page = "<!doctype html><title>there</title><p>the page</p>";
                let _ = write!(
                    line,
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\n\
                     Content-Length: {}\r\nConnection: close\r\n\r\n{page}",
                    page.len()
                );
            }
        });
    }
    said(&lines, &format!("showing {address}"), &mut heard);
    assert!(asked.load(Ordering::SeqCst) >= 1, "{heard:?}");

    // The browser is ended under the keeper: the keeping ends, and says
    // that the browser is gone, so that the machine starts a fresh one.
    let ended = Command::new("kill")
        .args(["-9", &id.to_string()])
        .status()
        .unwrap();
    assert!(ended.success());
    let until = Instant::now() + Duration::from_secs(60);
    while !keeping.is_finished() {
        assert!(Instant::now() < until, "the keeping did not end: {heard:?}");
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(keeping.join().unwrap(), "the browser closed its pipe");
}
