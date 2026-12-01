//! The station as a satellite's screen: `screen` keeps a browser on the
//! satellite's page, inside the compositor that shows it, and `screen
//! prepare` tells the machine's devices beforehand how the touch panel
//! is turned.
//!
//! What the keeping is and does is the `evo-usher-screen` crate's to
//! say. It is told by its environment, as the satellite's service is:
//! `STATION_SCREEN_URL`, the page, and `STATION_SCREEN_TURN`, how the
//! screen is turned, among the variables that crate names.

use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};

use evo_usher_about::{refusal, REFUSED};
use evo_usher_screen::{
    browser_of, keep, kiosk, profile, reach, rules, status_page, turn, Browser,
    Config, Machine, RULES,
};

/// The commands, as the usage names them.
pub const COMMANDS: &[&str] = &["screen", "screen prepare"];

/// Runs the screen command in `arguments`, the words after `screen`.
pub fn run(program: &str, commands: &[&str], arguments: &[String]) -> ExitCode {
    let done = match arguments {
        [] => kept(program),
        [only] if only == "prepare" => prepared(),
        _ => {
            eprintln!(
                "{}",
                refusal(
                    program,
                    commands,
                    "screen takes prepare and nothing else"
                )
            );
            return ExitCode::from(REFUSED);
        }
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{program}: {why}");
            ExitCode::FAILURE
        }
    }
}

/// Keep the browser on the page until it has to be started afresh: the
/// machine starts the screen again when this ends.
fn kept(program: &str) -> Result<(), String> {
    let (config, mut wrong) = Config::read(|name| std::env::var(name).ok());
    for line in &wrong {
        eprintln!("{program}: {line}");
    }
    // A screen that is not turned is still a screen: it says so.
    if let Err(why) = turn(&config) {
        eprintln!("{program}: {why}");
        wrong.push(why);
    }
    let runtime = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("evo-usher-screen");
    let page = runtime.join("status.html");
    std::fs::create_dir_all(&runtime)
        .and_then(|()| std::fs::write(&page, status_page()))
        .map_err(|e| format!("{} is not written: {e}", page.display()))?;
    let status = format!("file://{}", page.display());
    let browser = browser_of(&config).ok_or(
        "no browser is on this machine: install chromium, or name the \
         browser's program in STATION_SCREEN_BROWSER",
    )?;
    let files = profile(&config, &runtime)
        .map_err(|e| format!("the browser's files are not made ready: {e}"))?;
    let mut shown = Browser::start(&browser, &kiosk(&files, &status))
        .map_err(|e| format!("{} does not start: {e}", browser.display()))?;
    let ended = keep(
        &mut shown,
        &config,
        &wrong,
        &status,
        &reach,
        &Machine::here,
        &mut |line| eprintln!("{program}: {line}"),
    );
    shown.stop();
    Err(format!("{ended}; the screen starts afresh"))
}

/// Tell the machine's devices how the touch panel is turned, before the
/// compositor starts: as root, which the service is for this one step.
fn prepared() -> Result<(), String> {
    let (config, _) = Config::read(|name| std::env::var(name).ok());
    let file = PathBuf::from(RULES);
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)
            .map_err(|e| format!("{} is not made: {e}", folder.display()))?;
    }
    std::fs::write(&file, rules(config.touch))
        .map_err(|e| format!("{} is not written: {e}", file.display()))?;
    for with in [
        &["control", "--reload"][..],
        &["trigger", "--subsystem-match=input", "--action=change"][..],
        &["settle", "--timeout=5"][..],
    ] {
        let ran = Command::new("udevadm")
            .args(with)
            .stdin(Stdio::null())
            .status()
            .map_err(|e| format!("udevadm does not run: {e}"))?;
        if !ran.success() {
            return Err(format!("udevadm {} did not succeed", with.join(" ")));
        }
    }
    Ok(())
}
