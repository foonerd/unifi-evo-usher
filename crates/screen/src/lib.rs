//! The screen of a satellite on a machine of its own: a browser kept on
//! the satellite's page.
//!
//! The machine starts a compositor that shows one program, and that
//! program is the keeper here. It turns the screen as it is told to,
//! starts the browser as a kiosk and speaks to it over a pipe of its
//! own, shows a page of its own until the satellite's page can be
//! reached and again whenever it is lost, and ends when the browser no
//! longer answers, so that the machine starts a fresh one.
//!
//! So a screen comes back by itself: after the machine is started,
//! whether or not its network is there yet; after the network or the
//! usher was away, when the page is loaded afresh; and after the
//! browser crashed or hung.
//!
//! [`Config`] is what it is told, in the machine's environment.
//! [`Browser`] is the browser on its pipe. [`keep`] is the keeping
//! itself, which asks nothing of a machine and is tried with a browser
//! that is none. [`rules`] is what the machine's devices are told
//! before the compositor starts, so that a touch turns with the screen.

use std::collections::VecDeque;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

/// The page the keeper shows while the satellite's page is not there,
/// but for its words.
const STATUS_PAGE: &str = include_str!("status.html");

/// The words of the status page, in every language the usher speaks:
/// each language's code, and its file.
pub const WORDS: [(&str, &str); 11] = [
    ("en", include_str!("lang/en.json")),
    ("de", include_str!("lang/de.json")),
    ("es", include_str!("lang/es.json")),
    ("fr", include_str!("lang/fr.json")),
    ("it", include_str!("lang/it.json")),
    ("ja", include_str!("lang/ja.json")),
    ("nl", include_str!("lang/nl.json")),
    ("pl", include_str!("lang/pl.json")),
    ("pt", include_str!("lang/pt.json")),
    ("ru", include_str!("lang/ru.json")),
    ("zh", include_str!("lang/zh.json")),
];

/// The page the keeper shows while the satellite's page is not there:
/// what stands between the screen and its page, in the language of the
/// machine's browser, and where a touch on it is felt.
pub fn status_page() -> String {
    let words: serde_json::Map<String, Value> = WORDS
        .iter()
        .map(|(code, file)| {
            (
                code.to_string(),
                serde_json::from_str(file).expect("a language's words"),
            )
        })
        .collect();
    STATUS_PAGE.replacen("/*WORDS*/{}", &Value::Object(words).to_string(), 1)
}

/// How long between two tries to reach the satellite's page.
pub const TRY_EVERY: Duration = Duration::from_secs(2);
/// How long a try to reach it may take.
pub const TRY_WITHIN: Duration = Duration::from_secs(4);
/// How long between two looks at the page on the screen.
pub const LOOK_EVERY: Duration = Duration::from_secs(5);
/// How long the browser may take over an answer.
pub const ANSWER_WITHIN: Duration = Duration::from_secs(10);
/// How long the browser may take over a page.
pub const PAGE_WITHIN: Duration = Duration::from_secs(30);
/// How many looks in a row may go unanswered before the keeper ends.
pub const MOST_UNANSWERED: u32 = 3;
/// How many looks in a row the page's machine may be away before the
/// status page takes the page's place: a moment's loss of the network
/// is the page's own to ride out, which asks the usher again by itself.
pub const MOST_AWAY: u32 = 3;
/// How long the browser may take to start.
pub const START_WITHIN: Duration = Duration::from_secs(60);
/// How long a page that was reached and did not load is left alone
/// before it is tried again: the browser's own page of the failure is
/// not flashed up every two seconds.
pub const TRY_AGAIN_AFTER: Duration = Duration::from_secs(10);

/// What is evaluated in the page: where it is, and the HTTP status it
/// was loaded with.
const PAGE_STATE: &str = "JSON.stringify({href: location.href, status: \
     (performance.getEntriesByType('navigation')[0] || {}).responseStatus || 0})";

/// How a screen is turned, counted as its compositor counts it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turn {
    /// As the panel is.
    None,
    /// By a quarter.
    By90,
    /// Upside down.
    By180,
    /// By three quarters.
    By270,
}

impl Turn {
    /// The turn `text` names: `normal`, `90`, `180` or `270`.
    pub fn read(text: &str) -> Option<Turn> {
        match text {
            "normal" | "0" => Some(Turn::None),
            "90" => Some(Turn::By90),
            "180" => Some(Turn::By180),
            "270" => Some(Turn::By270),
            _ => None,
        }
    }

    /// The turn as the compositor is told it.
    pub fn name(self) -> &'static str {
        match self {
            Turn::None => "normal",
            Turn::By90 => "90",
            Turn::By180 => "180",
            Turn::By270 => "270",
        }
    }

    /// What a touch panel is told so that a touch lands where the
    /// turned picture is: the calibration matrix of libinput, which
    /// turns what the panel feels. Nothing for a screen as the panel
    /// is.
    pub fn touch(self) -> Option<&'static str> {
        match self {
            Turn::None => None,
            Turn::By90 => Some("0 -1 1 1 0 0"),
            Turn::By180 => Some("-1 0 1 0 -1 1"),
            Turn::By270 => Some("0 1 0 -1 0 1"),
        }
    }
}

/// What the keeper is told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// The page the browser is kept on; none where none is named.
    pub address: Option<String>,
    /// How the screen is turned.
    pub turn: Turn,
    /// How the touch panel is turned: as the screen, unless it is said
    /// otherwise for a panel that is turned already.
    pub touch: Turn,
    /// The screen that is turned, by its name; the first one otherwise.
    pub output: Option<String>,
    /// Whether the browser keeps what it holds from one start to the
    /// next, as a screen that was adopted itself has to.
    pub kept: bool,
    /// The browser, where it is not one of the usual ones.
    pub browser: Option<PathBuf>,
    /// Where the browser keeps what it keeps.
    pub state: PathBuf,
}

/// Where the keeper keeps the browser's own files, unless it is told.
pub const STATE: &str = "/var/lib/evo-usher-screen";

impl Config {
    /// The configuration in the variables `read` gives, by their names,
    /// and what is wrong with it, for a person to read. What is wrong
    /// is left as if it were not said, so that a screen shows what is
    /// wrong and not nothing.
    ///
    /// `STATION_SCREEN_URL` is the page; without it, on a machine that
    /// runs the satellite as a service (`STATION_UNIT` is named), it is
    /// that service, at the address `STATION_HTTP` says it listens on.
    /// `STATION_SCREEN_TURN` and `STATION_SCREEN_TOUCH_TURN` are
    /// `normal`, `90`, `180` or `270`. `STATION_SCREEN_OUTPUT` names a
    /// screen. `STATION_SCREEN_PROFILE` is `kept` or `fresh`: kept
    /// where the page is the unit's own, fresh where it is the
    /// service's, unless it is said. `STATION_SCREEN_BROWSER` is the
    /// browser's program, and `STATION_SCREEN_STATE` where it keeps its
    /// files.
    pub fn read(
        read: impl Fn(&str) -> Option<String>,
    ) -> (Config, Vec<String>) {
        let mut wrong = Vec::new();
        let given = |name: &str| {
            read(name)
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        };
        let own = given("STATION_SCREEN_URL");
        let services = given("STATION_UNIT").is_some();
        let address = match own {
            Some(url) if where_of(&url).is_some() => Some(url),
            Some(url) => {
                wrong.push(format!(
                    "STATION_SCREEN_URL is \"{url}\": an address that \
                     begins with http:// or https://"
                ));
                None
            }
            None if services => match services_address(given("STATION_HTTP")) {
                Ok(address) => Some(address),
                Err(why) => {
                    wrong.push(why);
                    None
                }
            },
            None => None,
        };
        let mut turn_of = |name: &str| match given(name) {
            None => None,
            Some(said) => match Turn::read(&said) {
                Some(turn) => Some(turn),
                None => {
                    wrong.push(format!(
                        "{name} is \"{said}\": normal, 90, 180 or 270"
                    ));
                    None
                }
            },
        };
        let turn = turn_of("STATION_SCREEN_TURN").unwrap_or(Turn::None);
        let touch = turn_of("STATION_SCREEN_TOUCH_TURN").unwrap_or(turn);
        let kept = match given("STATION_SCREEN_PROFILE").as_deref() {
            None => own_page(&read),
            Some("kept") => true,
            Some("fresh") => false,
            Some(said) => {
                wrong.push(format!(
                    "STATION_SCREEN_PROFILE is \"{said}\": kept or fresh"
                ));
                own_page(&read)
            }
        };
        (
            Config {
                address,
                turn,
                touch,
                output: given("STATION_SCREEN_OUTPUT"),
                kept,
                browser: given("STATION_SCREEN_BROWSER").map(PathBuf::from),
                state: given("STATION_SCREEN_STATE")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from(STATE)),
            },
            wrong,
        )
    }
}

/// Whether the page is one the screen is told by its own address: the
/// unit's page, which the browser itself is adopted on.
fn own_page(read: &impl Fn(&str) -> Option<String>) -> bool {
    read("STATION_SCREEN_URL").is_some_and(|url| !url.trim().is_empty())
}

/// The address of the satellite as a service on this machine, from
/// where it is said to listen for HTTP: port 80 on every address unless
/// it is said.
fn services_address(listens: Option<String>) -> Result<String, String> {
    let listens = listens.unwrap_or_else(|| "0.0.0.0:80".to_string());
    if listens == "off" {
        return Err("STATION_HTTP is off: the screen opens the satellite \
                    on this machine over HTTP, so name where it listens, \
                    as 127.0.0.1:8480"
            .to_string());
    }
    let at: std::net::SocketAddr = listens.parse().map_err(|_| {
        format!(
            "STATION_HTTP is \"{listens}\": an address and a port, as \
             127.0.0.1:8480"
        )
    })?;
    let host = if at.ip().is_unspecified() {
        "127.0.0.1".to_string()
    } else if at.is_ipv6() {
        format!("[{}]", at.ip())
    } else {
        at.ip().to_string()
    };
    Ok(match at.port() {
        80 => format!("http://{host}/"),
        port => format!("http://{host}:{port}/"),
    })
}

/// The machine and the port an address is answered at: its host, and
/// the port it names or the one its scheme has. Nothing for what is no
/// HTTP or HTTPS address.
pub fn where_of(address: &str) -> Option<(String, u16)> {
    let (rest, usual) = match address.strip_prefix("https://") {
        Some(rest) => (rest, 443),
        None => (address.strip_prefix("http://")?, 80),
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let authority = authority.rsplit('@').next().unwrap_or_default();
    let (host, port) = if let Some(inner) = authority.strip_prefix('[') {
        let (host, after) = inner.split_once(']')?;
        (host, after.strip_prefix(':'))
    } else {
        match authority.rsplit_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        }
    };
    if host.is_empty() || host.contains(char::is_whitespace) {
        return None;
    }
    let port = match port {
        None | Some("") => usual,
        Some(port) => port.parse().ok()?,
    };
    Some((host.to_string(), port))
}

/// Why the satellite's page is not on the screen, as the status page
/// has words for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    /// No page is named.
    NotSet,
    /// The machine has no address on a network.
    NoNetwork,
    /// The name of the page's machine is not known.
    NameNotFound,
    /// Nothing listens where the page is.
    Refused,
    /// Nothing answered in time.
    NoAnswer,
    /// There is no way to the page's machine.
    NoRoute,
    /// The page was reached and did not load: what the browser said.
    NotLoaded(String),
    /// The page's server answered with this status.
    Answered(u16),
}

impl Why {
    /// The word the status page knows it by.
    pub fn code(&self) -> &'static str {
        match self {
            Why::NotSet => "not_set",
            Why::NoNetwork => "no_network",
            Why::NameNotFound => "name_not_found",
            Why::Refused => "refused",
            Why::NoAnswer => "no_answer",
            Why::NoRoute => "no_route",
            Why::NotLoaded(_) => "not_loaded",
            Why::Answered(_) => "answered",
        }
    }

    /// What is said of it in the machine's log.
    pub fn said(&self) -> String {
        match self {
            Why::NotLoaded(what) => format!("not_loaded ({what})"),
            Why::Answered(status) => format!("answered {status}"),
            other => other.code().to_string(),
        }
    }
}

/// Try whether something listens at `host` and `port`: a connection is
/// opened and closed, and nothing is asked. Whether the page there is
/// the right one, and whether its certificate is believed, is the
/// browser's to say.
pub fn reach(host: &str, port: u16) -> Result<(), Why> {
    let found = (host, port)
        .to_socket_addrs()
        .map_err(|_| Why::NameNotFound)?
        .collect::<Vec<_>>();
    let mut why = Why::NameNotFound;
    for at in found {
        match TcpStream::connect_timeout(&at, TRY_WITHIN) {
            Ok(_) => return Ok(()),
            Err(error) => {
                why = match error.kind() {
                    std::io::ErrorKind::ConnectionRefused => Why::Refused,
                    std::io::ErrorKind::NetworkUnreachable
                    | std::io::ErrorKind::HostUnreachable
                    | std::io::ErrorKind::NetworkDown => Why::NoRoute,
                    _ => Why::NoAnswer,
                }
            }
        }
    }
    Err(why)
}

/// What the status page says of the machine itself.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Machine {
    /// Its name.
    pub name: String,
    /// Its addresses on its networks, one after the other.
    pub addresses: String,
}

impl Machine {
    /// The machine the keeper runs on, as it is now.
    pub fn here() -> Machine {
        let name = std::fs::read_to_string("/proc/sys/kernel/hostname")
            .map(|name| name.trim().to_string())
            .unwrap_or_default();
        let addresses = Command::new("hostname")
            .arg("-I")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .map(|said| {
                String::from_utf8_lossy(&said.stdout)
                    .split_whitespace()
                    .filter(|address| !address.contains(':'))
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default();
        Machine { name, addresses }
    }
}

/// What went wrong with the browser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trouble {
    /// It is gone: it ended, or closed its pipe.
    Gone(String),
    /// It did not answer in time.
    Slow(String),
    /// It refused what it was asked.
    Refused(String),
}

impl std::fmt::Display for Trouble {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Trouble::Gone(what)
            | Trouble::Slow(what)
            | Trouble::Refused(what) => f.write_str(what),
        }
    }
}

/// The browser, as the keeper needs it: the one page it shows.
pub trait Shown {
    /// Find the page the browser shows.
    fn attach(&mut self) -> Result<(), Trouble>;
    /// Load an address; what the browser says where it does not load.
    fn go(&mut self, address: &str) -> Result<Option<String>, Trouble>;
    /// Where the page is, and the HTTP status it was loaded with.
    fn stands(&mut self) -> Result<(String, u16), Trouble>;
    /// Tell the status page what to show; whether it is the page on
    /// the screen.
    fn tell(&mut self, status: &Value) -> Result<bool, Trouble>;
    /// Wait, and notice meanwhile that the browser is gone.
    fn rest(&mut self, time: Duration) -> Result<(), Trouble>;
    /// Whether the page has crashed.
    fn crashed(&self) -> bool;
}

/// Keep the page `config` names on the screen, until the browser has to
/// be started afresh: why, for the machine's log.
///
/// The status page, at `status`, is shown until the page answers and
/// whenever it is lost; `wrong` is what is wrong with the settings,
/// which it says. `reach` tries the page's machine, `machine` says what
/// this one is called and reached at, and `log` takes what is said of
/// it all.
pub fn keep(
    shown: &mut dyn Shown,
    config: &Config,
    wrong: &[String],
    status: &str,
    reach: &dyn Fn(&str, u16) -> Result<(), Why>,
    machine: &dyn Fn() -> Machine,
    log: &mut dyn FnMut(String),
) -> String {
    let started = Instant::now();
    loop {
        match shown.attach() {
            Ok(()) => break,
            Err(Trouble::Gone(what)) => return what,
            Err(why) => {
                if started.elapsed() > START_WITHIN {
                    return format!("the browser did not start: {why}");
                }
                if let Err(gone) = shown.rest(Duration::from_secs(1)) {
                    return gone.to_string();
                }
            }
        }
    }

    let target = config.address.as_deref().and_then(where_of);
    let mut showing = false;
    let mut unanswered = 0;
    let mut away = 0;
    let mut last: Option<Why> = None;
    // A page that was reached and did not load is left alone a while.
    let mut not_before: Option<Instant> = None;
    loop {
        if shown.crashed() {
            return "the page crashed".to_string();
        }
        let turn = (|| -> Result<Duration, Trouble> {
            if showing {
                let (href, answered) = shown.stands()?;
                if let Some(why) = lost(&href, answered, status) {
                    log(format!("the page is lost: {}", why.said()));
                    showing = false;
                    last = Some(why);
                    not_before = Some(Instant::now() + TRY_AGAIN_AFTER);
                    return Ok(Duration::ZERO);
                }
                // A page stays on the screen of a machine whose network
                // is gone, or whose usher is: its machine is tried as
                // well, and a page whose machine stays away gives way
                // to the status page, to be loaded afresh once it is
                // back.
                if let Some((host, port)) = &target {
                    match reach(host, *port) {
                        Ok(()) => away = 0,
                        Err(why) => {
                            away += 1;
                            if away >= MOST_AWAY {
                                log(format!(
                                    "the page's machine is away: {}",
                                    why.said()
                                ));
                                showing = false;
                                away = 0;
                                return Ok(Duration::ZERO);
                            }
                        }
                    }
                }
                return Ok(LOOK_EVERY);
            }
            let here = machine();
            let waits = not_before.is_some_and(|until| Instant::now() < until);
            let why = match (&config.address, &target) {
                (Some(address), Some((host, port))) if !waits => {
                    match reach(host, *port) {
                        Ok(()) => match shown.go(address)? {
                            None => {
                                log(format!("showing {address}"));
                                showing = true;
                                last = None;
                                not_before = None;
                                return Ok(LOOK_EVERY);
                            }
                            Some(said) => {
                                not_before =
                                    Some(Instant::now() + TRY_AGAIN_AFTER);
                                Why::NotLoaded(said)
                            }
                        },
                        Err(_) if here.addresses.is_empty() => Why::NoNetwork,
                        Err(why) => why,
                    }
                }
                (Some(_), Some(_)) => last.clone().unwrap_or(Why::NoAnswer),
                _ => Why::NotSet,
            };
            if last.as_ref() != Some(&why) {
                log(format!(
                    "waiting for {}: {}",
                    config.address.as_deref().unwrap_or("an address"),
                    why.said()
                ));
                last = Some(why.clone());
            }
            let told = json!({
                "why": why.code(),
                "detail": match &why {
                    Why::NotLoaded(said) => json!(said),
                    Why::Answered(status) => json!(status),
                    _ => Value::Null,
                },
                "target": target.as_ref().map(|(host, port)| match port {
                    80 | 443 => host.clone(),
                    port => format!("{host}:{port}"),
                }),
                "name": here.name,
                "addresses": here.addresses,
                "wrong": wrong,
            });
            if !shown.tell(&told)? {
                shown.go(status)?;
                shown.tell(&told)?;
            }
            Ok(TRY_EVERY)
        })();
        match turn {
            Ok(wait) => {
                unanswered = 0;
                if let Err(gone) = shown.rest(wait) {
                    return gone.to_string();
                }
            }
            Err(Trouble::Gone(what)) => return what,
            Err(why) => {
                unanswered += 1;
                if unanswered >= MOST_UNANSWERED {
                    return format!("the browser does not answer: {why}");
                }
                if let Err(gone) = shown.rest(Duration::from_secs(1)) {
                    return gone.to_string();
                }
            }
        }
    }
}

/// Why the page on the screen is not the satellite's page, where it is
/// not.
fn lost(href: &str, answered: u16, status: &str) -> Option<Why> {
    if href.starts_with("chrome-error:") {
        return Some(Why::NotLoaded("the page could not be loaded".into()));
    }
    if href.starts_with(status) {
        return Some(Why::NotLoaded("the page left the screen".into()));
    }
    if answered >= 400 {
        return Some(Why::Answered(answered));
    }
    None
}

/// What the browser is started with, to show one page on the whole
/// screen and nothing of its own: the profile it keeps its files in,
/// and the first page.
pub fn kiosk(profile: &Path, first: &str) -> Vec<String> {
    let mut with: Vec<String> = [
        "--kiosk",
        "--ozone-platform=wayland",
        "--remote-debugging-pipe",
        "--no-first-run",
        "--no-default-browser-check",
        "--noerrdialogs",
        "--disable-pinch",
        "--overscroll-history-navigation=0",
        "--hide-crash-restore-bubble",
        "--password-store=basic",
        "--disable-component-update",
        "--disable-features=Translate",
    ]
    .iter()
    .map(|flag| flag.to_string())
    .collect();
    with.push(format!("--user-data-dir={}", profile.display()));
    with.push(first.to_string());
    with
}

/// The browsers looked for, in this order, where none is named.
pub const BROWSERS: [&str; 4] = [
    "/usr/bin/chromium",
    "/usr/bin/chromium-browser",
    "/usr/bin/google-chrome",
    "/usr/bin/google-chrome-stable",
];

/// The browser's program: the one `config` names, or the first of the
/// usual ones that is on the machine.
pub fn browser_of(config: &Config) -> Option<PathBuf> {
    match &config.browser {
        Some(named) => named.is_file().then(|| named.clone()),
        None => BROWSERS
            .iter()
            .map(PathBuf::from)
            .find(|program| program.is_file()),
    }
}

/// The directory the browser keeps its files in, made ready: the kept
/// one under the keeper's state, with what an unclean end left in the
/// way of the next start taken out; or a fresh one for this start
/// alone, under `runtime`.
pub fn profile(config: &Config, runtime: &Path) -> std::io::Result<PathBuf> {
    if config.kept {
        let profile = config.state.join("profile");
        std::fs::create_dir_all(&profile)?;
        for lock in ["SingletonLock", "SingletonCookie", "SingletonSocket"] {
            match std::fs::remove_file(profile.join(lock)) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e),
            }
        }
        return Ok(profile);
    }
    let profile = runtime.join("profile");
    match std::fs::remove_dir_all(&profile) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    std::fs::create_dir_all(&profile)?;
    Ok(profile)
}

/// The browser, spoken to over a pipe of its own.
pub struct Browser {
    child: Child,
    commands: ChildStdin,
    answers: Receiver<Option<Value>>,
    /// What came between two answers and was not looked at yet.
    last: u64,
    session: Option<String>,
    crashed: bool,
    waiting: VecDeque<Value>,
}

impl Browser {
    /// Start `program` with `arguments`, among them
    /// `--remote-debugging-pipe`: the browser reads what it is asked on
    /// its file descriptor 3 and answers on 4, and those are the two
    /// ends kept here.
    pub fn start(
        program: &Path,
        arguments: &[String],
    ) -> std::io::Result<Browser> {
        // A shell hands the two pipes on as the descriptors the browser
        // looks for, and becomes the browser.
        let mut child = Command::new("/bin/sh")
            .arg("-c")
            .arg(r#"exec "$0" "$@" 3<&0 4>&1 0</dev/null 1>&2"#)
            .arg(program)
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()?;
        let commands = child.stdin.take().expect("a pipe to the browser");
        let mut said = child.stdout.take().expect("a pipe from the browser");
        let (heard, answers) = channel();
        std::thread::spawn(move || {
            let mut kept = Vec::new();
            let mut read = [0u8; 65536];
            loop {
                match said.read(&mut read) {
                    Ok(0) | Err(_) => {
                        let _ = heard.send(None);
                        return;
                    }
                    Ok(some) => kept.extend_from_slice(&read[..some]),
                }
                while let Some(end) = kept.iter().position(|byte| *byte == 0) {
                    let message: Vec<u8> = kept.drain(..=end).collect();
                    let whole = &message[..message.len() - 1];
                    if let Ok(message) = serde_json::from_slice(whole) {
                        if heard.send(Some(message)).is_err() {
                            return;
                        }
                    }
                }
            }
        });
        Ok(Browser {
            child,
            commands,
            answers,
            last: 0,
            session: None,
            crashed: false,
            waiting: VecDeque::new(),
        })
    }

    /// The browser's process, as the machine numbers it.
    pub fn id(&self) -> u32 {
        self.child.id()
    }

    /// What the browser says next, within `time`.
    fn hear(&mut self, time: Duration) -> Result<Option<Value>, Trouble> {
        if let Some(message) = self.waiting.pop_front() {
            return Ok(Some(message));
        }
        match self.answers.recv_timeout(time) {
            Ok(Some(message)) => Ok(Some(message)),
            Ok(None) | Err(RecvTimeoutError::Disconnected) => {
                Err(Trouble::Gone("the browser closed its pipe".to_string()))
            }
            Err(RecvTimeoutError::Timeout) => Ok(None),
        }
    }

    /// Take note of what the browser says unasked.
    fn noted(&mut self, message: &Value) {
        match message["method"].as_str() {
            Some("Target.targetCrashed" | "Inspector.targetCrashed") => {
                self.crashed = true;
            }
            Some("Target.detachedFromTarget") => self.session = None,
            _ => {}
        }
    }

    /// Ask the browser one thing and wait for its answer.
    pub fn call(
        &mut self,
        method: &str,
        params: Value,
        session: Option<&str>,
        within: Duration,
    ) -> Result<Value, Trouble> {
        self.last += 1;
        let mut asked =
            json!({ "id": self.last, "method": method, "params": params });
        if let Some(session) = session {
            asked["sessionId"] = json!(session);
        }
        let mut sent = asked.to_string().into_bytes();
        sent.push(0);
        self.commands
            .write_all(&sent)
            .and_then(|()| self.commands.flush())
            .map_err(|e| {
                Trouble::Gone(format!("the browser is not reached: {e}"))
            })?;
        let until = Instant::now() + within;
        loop {
            let left = until.saturating_duration_since(Instant::now());
            let Some(message) = self.hear(left)? else {
                return Err(Trouble::Slow(format!(
                    "no answer from the browser to {method}"
                )));
            };
            if message["id"].as_u64() != Some(self.last) {
                self.noted(&message);
                continue;
            }
            if let Some(refused) = message.get("error") {
                let why = refused["message"]
                    .as_str()
                    .unwrap_or("refused")
                    .to_string();
                // The page went away: it is found again next time.
                if session.is_some() && why.contains("ession") {
                    self.session = None;
                }
                return Err(Trouble::Refused(why));
            }
            return Ok(message["result"].clone());
        }
    }

    /// The session with the page the browser shows.
    fn page(&mut self) -> Result<String, Trouble> {
        if let Some(session) = &self.session {
            return Ok(session.clone());
        }
        let targets =
            self.call("Target.getTargets", json!({}), None, ANSWER_WITHIN)?;
        let page = targets["targetInfos"]
            .as_array()
            .and_then(|targets| {
                targets.iter().find(|target| target["type"] == "page")
            })
            .and_then(|page| page["targetId"].as_str())
            .ok_or_else(|| {
                Trouble::Refused("the browser has no page yet".to_string())
            })?
            .to_string();
        let attached = self.call(
            "Target.attachToTarget",
            json!({ "targetId": page, "flatten": true }),
            None,
            ANSWER_WITHIN,
        )?;
        let session = attached["sessionId"]
            .as_str()
            .ok_or_else(|| {
                Trouble::Refused("the browser gave no session".to_string())
            })?
            .to_string();
        self.session = Some(session.clone());
        Ok(session)
    }

    /// Evaluate an expression in the page, and what it gives.
    pub fn evaluate(&mut self, expression: &str) -> Result<Value, Trouble> {
        let session = self.page()?;
        let result = self.call(
            "Runtime.evaluate",
            json!({ "expression": expression, "returnByValue": true }),
            Some(&session),
            ANSWER_WITHIN,
        )?;
        if result.get("exceptionDetails").is_some() {
            return Err(Trouble::Refused(
                "the script failed in the page".to_string(),
            ));
        }
        Ok(result["result"]["value"].clone())
    }

    /// End the browser: it is asked to close, and ended where it does
    /// not.
    pub fn stop(mut self) {
        let _ =
            self.call("Browser.close", json!({}), None, Duration::from_secs(2));
        let until = Instant::now() + Duration::from_secs(5);
        while Instant::now() < until {
            if let Ok(Some(_)) = self.child.try_wait() {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Shown for Browser {
    fn attach(&mut self) -> Result<(), Trouble> {
        self.call(
            "Target.setDiscoverTargets",
            json!({ "discover": true }),
            None,
            ANSWER_WITHIN,
        )?;
        self.page().map(|_| ())
    }

    fn go(&mut self, address: &str) -> Result<Option<String>, Trouble> {
        let session = self.page()?;
        let result = self.call(
            "Page.navigate",
            json!({ "url": address }),
            Some(&session),
            PAGE_WITHIN,
        )?;
        Ok(result["errorText"].as_str().map(str::to_string))
    }

    fn stands(&mut self) -> Result<(String, u16), Trouble> {
        let said = self.evaluate(PAGE_STATE)?;
        let state: Value = serde_json::from_str(said.as_str().unwrap_or("{}"))
            .unwrap_or(Value::Null);
        Ok((
            state["href"].as_str().unwrap_or_default().to_string(),
            state["status"]
                .as_u64()
                .and_then(|status| u16::try_from(status).ok())
                .unwrap_or(0),
        ))
    }

    fn tell(&mut self, status: &Value) -> Result<bool, Trouble> {
        let shown = self.evaluate(&format!(
            "typeof setStatus === 'function' && setStatus({status})"
        ))?;
        Ok(shown == true)
    }

    fn rest(&mut self, time: Duration) -> Result<(), Trouble> {
        let until = Instant::now() + time;
        loop {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(());
            }
            match self.answers.recv_timeout(left) {
                Ok(Some(message)) => self.noted(&message),
                Ok(None) | Err(RecvTimeoutError::Disconnected) => {
                    return Err(Trouble::Gone(
                        "the browser closed its pipe".to_string(),
                    ))
                }
                Err(RecvTimeoutError::Timeout) => return Ok(()),
            }
        }
    }

    fn crashed(&self) -> bool {
        self.crashed
    }
}

/// The names of the screens the compositor has switched on, from what
/// `wlr-randr` says of them: a screen's name begins its line, and what
/// is said of it stands under it, set in.
pub fn screens(said: &str) -> Vec<String> {
    let mut found: Vec<(String, bool)> = Vec::new();
    for line in said.lines() {
        if line.starts_with(char::is_whitespace) {
            if line.trim() == "Enabled: no" {
                if let Some(screen) = found.last_mut() {
                    screen.1 = false;
                }
            }
        } else if let Some(name) = line.split_whitespace().next() {
            found.push((name.to_string(), true));
        }
    }
    found
        .into_iter()
        .filter(|(_, on)| *on)
        .map(|(name, _)| name)
        .collect()
}

/// Turn the screen as `config` says, from inside the compositor's
/// session, with `wlr-randr`: the compositor turns no screen by
/// itself, whatever the machine's own settings say of the panel.
/// Nothing is done for a screen that stays as its panel is.
pub fn turn(config: &Config) -> Result<(), String> {
    if config.turn == Turn::None {
        return Ok(());
    }
    let ask = |with: &[&str]| -> Result<String, String> {
        let said = Command::new("wlr-randr")
            .args(with)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| {
                format!(
                    "the screen is not turned: wlr-randr does not run ({e})"
                )
            })?;
        if !said.status.success() {
            return Err(format!(
                "the screen is not turned: wlr-randr says {}",
                String::from_utf8_lossy(&said.stderr).trim()
            ));
        }
        Ok(String::from_utf8_lossy(&said.stdout).into_owned())
    };
    let screen = match &config.output {
        Some(named) => named.clone(),
        None => screens(&ask(&[])?).into_iter().next().ok_or_else(|| {
            "the screen is not turned: the compositor names no screen"
                .to_string()
        })?,
    };
    ask(&["--output", &screen, "--transform", config.turn.name()]).map(|_| ())
}

/// Where the rules for the machine's devices are written: among those
/// that last until the machine is started again, so that the settings
/// are the one place a turn is said in.
pub const RULES: &str = "/run/udev/rules.d/90-evo-usher-screen.rules";

/// What the machine's devices are told before the compositor starts.
/// Every touch panel is turned as `touch` says: the compositor does
/// not turn a touch with its screen. And the inputs of a Raspberry
/// Pi's HDMI sockets, which stand for a remote control and make a
/// compositor draw a pointer on a panel that is touched, are left out.
pub fn rules(touch: Turn) -> String {
    let mut rules = String::from(
        "# Written by evo-usher-station at every start of the satellite's\n\
         # screen, from its settings. Change those, not this file.\n",
    );
    if let Some(matrix) = touch.touch() {
        rules.push_str(&format!(
            "ACTION!=\"remove\", SUBSYSTEM==\"input\", \
             ENV{{ID_INPUT_TOUCHSCREEN}}==\"1\", \
             ENV{{LIBINPUT_CALIBRATION_MATRIX}}=\"{matrix}\"\n"
        ));
    }
    rules.push_str(
        "ACTION!=\"remove\", SUBSYSTEM==\"input\", \
         ATTRS{name}==\"vc4-hdmi-[0-9]\", \
         ENV{LIBINPUT_IGNORE_DEVICE}=\"1\"\n",
    );
    rules
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(settings: &[(&str, &str)]) -> (Config, Vec<String>) {
        Config::read(|name| {
            settings
                .iter()
                .find(|(named, _)| *named == name)
                .map(|(_, value)| value.to_string())
        })
    }

    #[test]
    fn the_settings_are_read_and_what_is_wrong_is_said() {
        // Nothing said: no page, the screen as it is, a fresh profile.
        let (config, wrong) = told(&[]);
        assert_eq!(
            config,
            Config {
                address: None,
                turn: Turn::None,
                touch: Turn::None,
                output: None,
                kept: false,
                browser: None,
                state: PathBuf::from(STATE),
            }
        );
        assert!(wrong.is_empty());

        // The unit's own page: the browser is adopted itself, and keeps
        // what it holds. The touch panel turns with the screen.
        let (config, wrong) = told(&[
            ("STATION_SCREEN_URL", " https://usher.example/satellite/ "),
            ("STATION_SCREEN_TURN", "90"),
            ("STATION_SCREEN_OUTPUT", "DSI-2"),
        ]);
        assert!(wrong.is_empty(), "{wrong:?}");
        assert_eq!(
            config.address.as_deref(),
            Some("https://usher.example/satellite/")
        );
        assert_eq!((config.turn, config.touch), (Turn::By90, Turn::By90));
        assert_eq!(config.output.as_deref(), Some("DSI-2"));
        assert!(config.kept);

        // A machine that runs the satellite as a service: the page is
        // that service, and nothing is kept in the browser. A panel
        // that is turned already is said so.
        let (config, wrong) = told(&[
            ("STATION_UNIT", "https://192.0.2.10:8443"),
            ("STATION_HTTP", "127.0.0.1:8480"),
            ("STATION_SCREEN_TURN", "270"),
            ("STATION_SCREEN_TOUCH_TURN", "normal"),
        ]);
        assert!(wrong.is_empty(), "{wrong:?}");
        assert_eq!(config.address.as_deref(), Some("http://127.0.0.1:8480/"));
        assert_eq!((config.turn, config.touch), (Turn::By270, Turn::None));
        assert!(!config.kept);
        // Where the service listens on every address, the screen opens
        // this machine's own.
        let (config, _) = told(&[("STATION_UNIT", "https://192.0.2.10:8443")]);
        assert_eq!(config.address.as_deref(), Some("http://127.0.0.1/"));

        // What is wrong is said, and left as if it were not said.
        let (config, wrong) = told(&[
            ("STATION_SCREEN_URL", "usher.example"),
            ("STATION_SCREEN_TURN", "sideways"),
            ("STATION_SCREEN_PROFILE", "sometimes"),
        ]);
        assert_eq!((config.address, config.turn), (None, Turn::None));
        assert_eq!(
            wrong,
            [
                "STATION_SCREEN_URL is \"usher.example\": an address that \
                 begins with http:// or https://",
                "STATION_SCREEN_TURN is \"sideways\": normal, 90, 180 or 270",
                "STATION_SCREEN_PROFILE is \"sometimes\": kept or fresh",
            ]
        );
        let (config, wrong) = told(&[
            ("STATION_UNIT", "https://192.0.2.10:8443"),
            ("STATION_HTTP", "off"),
        ]);
        assert_eq!(config.address, None);
        assert_eq!(wrong.len(), 1, "{wrong:?}");
    }

    #[test]
    fn an_address_says_where_it_is_answered() {
        for (address, at) in [
            (
                "https://usher.example/satellite/",
                Some(("usher.example", 443)),
            ),
            ("http://usher.example", Some(("usher.example", 80))),
            ("http://127.0.0.1:8480/", Some(("127.0.0.1", 8480))),
            ("https://[2001:db8::1]:8443/x", Some(("2001:db8::1", 8443))),
            ("https://[2001:db8::1]/", Some(("2001:db8::1", 443))),
            (
                "https://user@usher.example:8443?x#y",
                Some(("usher.example", 8443)),
            ),
            ("usher.example", None),
            ("ftp://usher.example/", None),
            ("https://", None),
            ("https://usher.example:port/", None),
        ] {
            assert_eq!(
                where_of(address),
                at.map(|(host, port)| (host.to_string(), port)),
                "{address}"
            );
        }
    }

    #[test]
    fn a_touch_is_turned_with_its_screen_by_a_rule() {
        // A screen as its panel is: no touch panel is told anything.
        let rules_for = rules(Turn::None);
        assert!(!rules_for.contains("LIBINPUT_CALIBRATION_MATRIX"));
        assert!(rules_for.contains("LIBINPUT_IGNORE_DEVICE"));
        // Turned by a quarter, as tried on a Raspberry Pi's own panel.
        assert_eq!(
            rules(Turn::By90).lines().nth(2),
            Some(
                "ACTION!=\"remove\", SUBSYSTEM==\"input\", \
                 ENV{ID_INPUT_TOUCHSCREEN}==\"1\", \
                 ENV{LIBINPUT_CALIBRATION_MATRIX}=\"0 -1 1 1 0 0\""
            )
        );
        for (turn, name, matrix) in [
            (Turn::By90, "90", "0 -1 1 1 0 0"),
            (Turn::By180, "180", "-1 0 1 0 -1 1"),
            (Turn::By270, "270", "0 1 0 -1 0 1"),
        ] {
            assert_eq!(Turn::read(name), Some(turn));
            assert_eq!(turn.name(), name);
            assert_eq!(turn.touch(), Some(matrix));
        }
        assert_eq!(Turn::read("normal"), Some(Turn::None));
        assert_eq!(Turn::read("45"), None);
    }

    #[test]
    fn the_screens_that_are_on_are_read_from_what_is_said_of_them() {
        let said = "DSI-2 \"(null) (null) (DSI-2)\"\n  Make: (null)\n  \
                    Enabled: yes\n  Modes:\n    720x1280 px, 60.037998 Hz \
                    (preferred, current)\n  Transform: normal\nHDMI-A-1 \
                    \"Some maker\"\n  Enabled: no\nHDMI-A-2 \"Another\"\n  \
                    Enabled: yes\n";
        assert_eq!(screens(said), ["DSI-2", "HDMI-A-2"]);
        assert!(screens("").is_empty());
    }

    /// A browser that is none: what it is asked, and what it answers.
    struct Played {
        asked: Vec<String>,
        /// What each try to load an address gives, in turn; the last
        /// one again after that.
        loads: Vec<Option<String>>,
        /// Where the page stands at each look, in turn.
        stands: Vec<(String, u16)>,
        /// Whether the status page is the page on the screen.
        status_shown: bool,
        /// How many rests it takes before it is gone.
        rests: u32,
        slow: u32,
    }

    impl Played {
        fn new(rests: u32) -> Played {
            Played {
                asked: Vec::new(),
                loads: vec![None],
                stands: Vec::new(),
                status_shown: false,
                rests,
                slow: 0,
            }
        }
    }

    impl Shown for Played {
        fn attach(&mut self) -> Result<(), Trouble> {
            self.asked.push("attach".to_string());
            Ok(())
        }
        fn go(&mut self, address: &str) -> Result<Option<String>, Trouble> {
            self.asked.push(format!("go {address}"));
            if address.starts_with("file:") {
                self.status_shown = true;
                return Ok(None);
            }
            let said = if self.loads.len() > 1 {
                self.loads.remove(0)
            } else {
                self.loads[0].clone()
            };
            if said.is_none() {
                self.status_shown = false;
            }
            Ok(said)
        }
        fn stands(&mut self) -> Result<(String, u16), Trouble> {
            if self.slow > 0 {
                self.slow -= 1;
                self.asked.push("look, unanswered".to_string());
                return Err(Trouble::Slow("no answer".to_string()));
            }
            let stands = if self.stands.is_empty() {
                ("https://usher.example/satellite/".to_string(), 200)
            } else {
                self.stands.remove(0)
            };
            self.asked.push(format!("look {} {}", stands.0, stands.1));
            Ok(stands)
        }
        fn tell(&mut self, status: &Value) -> Result<bool, Trouble> {
            self.asked.push(format!(
                "tell {} {}",
                status["why"].as_str().unwrap(),
                status["target"].as_str().unwrap_or("-")
            ));
            Ok(self.status_shown)
        }
        fn rest(&mut self, _time: Duration) -> Result<(), Trouble> {
            if self.rests == 0 {
                return Err(Trouble::Gone("played out".to_string()));
            }
            self.rests -= 1;
            Ok(())
        }
        fn crashed(&self) -> bool {
            false
        }
    }

    const STATUS: &str = "file:///run/screen/status.html";

    fn kept_on(
        played: &mut Played,
        settings: &[(&str, &str)],
        reached: &dyn Fn(&str, u16) -> Result<(), Why>,
    ) -> (String, Vec<String>) {
        let (config, wrong) = told(settings);
        let mut said = Vec::new();
        let ended = keep(
            played,
            &config,
            &wrong,
            STATUS,
            reached,
            &|| Machine {
                name: "lobby".to_string(),
                addresses: "192.0.2.20".to_string(),
            },
            &mut |line| said.push(line),
        );
        (ended, said)
    }

    const PAGE: [(&str, &str); 1] =
        [("STATION_SCREEN_URL", "https://usher.example/satellite/")];

    #[test]
    fn the_status_page_stands_until_the_page_is_reached_and_then_the_page() {
        // Two tries find nothing listening; the third reaches the page.
        let tries = std::cell::Cell::new(0);
        let mut played = Played::new(4);
        let (ended, said) = kept_on(&mut played, &PAGE, &|host, port| {
            assert_eq!((host, port), ("usher.example", 443));
            tries.set(tries.get() + 1);
            if tries.get() < 3 {
                Err(Why::Refused)
            } else {
                Ok(())
            }
        });
        assert_eq!(ended, "played out");
        assert_eq!(
            played.asked,
            [
                "attach",
                // The status page is not on the screen yet: it is put
                // there, and told.
                "tell refused usher.example",
                "go file:///run/screen/status.html",
                "tell refused usher.example",
                "tell refused usher.example",
                "go https://usher.example/satellite/",
                "look https://usher.example/satellite/ 200",
                "look https://usher.example/satellite/ 200",
            ]
        );
        assert_eq!(
            said,
            [
                "waiting for https://usher.example/satellite/: refused",
                "showing https://usher.example/satellite/",
            ]
        );
    }

    #[test]
    fn a_page_that_is_lost_gives_way_to_the_status_page() {
        // The page stands, then the server answers 502 for it.
        let mut played = Played::new(3);
        played.stands = vec![
            ("https://usher.example/satellite/".to_string(), 200),
            ("https://usher.example/satellite/".to_string(), 502),
        ];
        let (_, said) = kept_on(&mut played, &PAGE, &|_, _| Ok(()));
        assert_eq!(
            played.asked,
            [
                "attach",
                "go https://usher.example/satellite/",
                "look https://usher.example/satellite/ 200",
                "look https://usher.example/satellite/ 502",
                // It is not tried again at once: the status page says
                // what the server answered.
                "tell answered usher.example",
                "go file:///run/screen/status.html",
                "tell answered usher.example",
            ]
        );
        assert_eq!(
            said,
            [
                "showing https://usher.example/satellite/",
                "the page is lost: answered 502",
            ]
        );
    }

    #[test]
    fn a_page_whose_machine_is_away_gives_way_and_is_loaded_afresh() {
        // Reached and shown; then away at three looks in a row; then
        // back.
        let tries = std::cell::Cell::new(0);
        let mut played = Played::new(8);
        let (_, said) = kept_on(&mut played, &PAGE, &|_, _| {
            tries.set(tries.get() + 1);
            match tries.get() {
                // The first load, and the first look.
                1 | 2 => Ok(()),
                // Three looks, and the first try from the status page.
                3..=6 => Err(Why::NoAnswer),
                _ => Ok(()),
            }
        });
        assert_eq!(
            played.asked,
            [
                "attach",
                "go https://usher.example/satellite/",
                "look https://usher.example/satellite/ 200",
                // One look at which it is away is ridden out by the
                // page itself; at the third the status page stands.
                "look https://usher.example/satellite/ 200",
                "look https://usher.example/satellite/ 200",
                "look https://usher.example/satellite/ 200",
                "tell no_answer usher.example",
                "go file:///run/screen/status.html",
                "tell no_answer usher.example",
                // Back: the page is loaded afresh.
                "go https://usher.example/satellite/",
                "look https://usher.example/satellite/ 200",
                "look https://usher.example/satellite/ 200",
            ]
        );
        assert_eq!(
            said,
            [
                "showing https://usher.example/satellite/",
                "the page's machine is away: no_answer",
                "waiting for https://usher.example/satellite/: no_answer",
                "showing https://usher.example/satellite/",
            ]
        );
    }

    #[test]
    fn a_page_that_does_not_load_is_said_and_left_alone_a_while() {
        let mut played = Played::new(3);
        played.loads = vec![Some("net::ERR_CERT_AUTHORITY_INVALID".into())];
        let (_, said) = kept_on(&mut played, &PAGE, &|_, _| Ok(()));
        // One try to load it, and no other while it is left alone.
        assert_eq!(
            played
                .asked
                .iter()
                .filter(|asked| *asked == "go https://usher.example/satellite/")
                .count(),
            1
        );
        assert!(played
            .asked
            .contains(&"tell not_loaded usher.example".to_string()));
        assert_eq!(
            said,
            ["waiting for https://usher.example/satellite/: not_loaded \
              (net::ERR_CERT_AUTHORITY_INVALID)"]
        );
    }

    #[test]
    fn a_browser_that_no_longer_answers_ends_the_keeping() {
        let mut played = Played::new(10);
        played.slow = 3;
        let (ended, _) = kept_on(&mut played, &PAGE, &|_, _| Ok(()));
        assert_eq!(ended, "the browser does not answer: no answer");
        assert_eq!(
            played.asked[2..],
            ["look, unanswered", "look, unanswered", "look, unanswered"]
        );
    }

    #[test]
    fn a_screen_that_is_told_no_page_says_so_and_what_is_wrong() {
        let mut played = Played::new(2);
        let (_, said) = kept_on(
            &mut played,
            &[("STATION_SCREEN_URL", "usher.example")],
            &|_, _| panic!("nothing is tried where no page is named"),
        );
        assert_eq!(
            played.asked,
            [
                "attach",
                "tell not_set -",
                "go file:///run/screen/status.html",
                "tell not_set -",
                "tell not_set -",
                "tell not_set -",
            ]
        );
        assert_eq!(said, ["waiting for an address: not_set"]);
    }

    #[test]
    fn the_browser_is_started_as_a_kiosk_on_a_pipe() {
        let with = kiosk(Path::new("/var/lib/screen/profile"), STATUS);
        assert!(with.contains(&"--kiosk".to_string()));
        assert!(with.contains(&"--remote-debugging-pipe".to_string()));
        assert!(with
            .contains(&"--user-data-dir=/var/lib/screen/profile".to_string()));
        assert_eq!(with.last().map(String::as_str), Some(STATUS));
        // Nothing lets the browser be reached from outside the keeper,
        // and nothing has it believe a certificate it should not.
        assert!(!with.iter().any(|flag| {
            flag.contains("remote-debugging-port") || flag.contains("ignore")
        }));
    }

    #[test]
    fn the_status_page_has_its_words_in_every_language() {
        let page = status_page();
        assert!(!page.contains("/*WORDS*/"));
        assert!(page.contains("\"waiting\":\"Waiting for the usher\""));
        // Every language says what English says, with the same values
        // in its texts, and a reason for every way a page is not
        // there.
        let english: serde_json::Map<String, Value> =
            serde_json::from_str(WORDS[0].1).unwrap();
        let values = |text: &str| -> Vec<String> {
            let mut found: Vec<String> = text
                .split('{')
                .skip(1)
                .filter_map(|rest| rest.split_once('}'))
                .map(|(name, _)| name.to_string())
                .collect();
            found.sort();
            found
        };
        for (code, file) in WORDS {
            let words: serde_json::Map<String, Value> =
                serde_json::from_str(file).unwrap();
            assert_eq!(
                words.keys().collect::<Vec<_>>(),
                english.keys().collect::<Vec<_>>(),
                "{code}"
            );
            for (key, text) in &words {
                let text = text.as_str().unwrap();
                assert!(!text.trim().is_empty(), "{code} {key}");
                assert_eq!(
                    values(text),
                    values(english[key].as_str().unwrap()),
                    "{code} {key}"
                );
            }
        }
        for why in [
            Why::NoNetwork,
            Why::NameNotFound,
            Why::Refused,
            Why::NoAnswer,
            Why::NoRoute,
            Why::NotLoaded(String::new()),
            Why::Answered(502),
        ] {
            assert!(
                english.contains_key(&format!("why.{}", why.code())),
                "{why:?}"
            );
        }
        assert!(english.contains_key(Why::NotSet.code()));
    }

    #[test]
    fn the_profile_is_kept_or_fresh() {
        let dir = tempfile::tempdir().unwrap();
        let (mut config, _) = told(&PAGE);
        config.state = dir.path().join("state");
        let kept = profile(&config, &dir.path().join("run")).unwrap();
        assert_eq!(kept, dir.path().join("state/profile"));
        // What a start left in the way of the next is taken out; what
        // the browser keeps stays.
        std::fs::write(kept.join("SingletonLock"), "").unwrap();
        std::fs::write(kept.join("Local State"), "kept").unwrap();
        profile(&config, &dir.path().join("run")).unwrap();
        assert!(!kept.join("SingletonLock").exists());
        assert!(kept.join("Local State").exists());

        config.kept = false;
        let fresh = profile(&config, &dir.path().join("run")).unwrap();
        assert_eq!(fresh, dir.path().join("run/profile"));
        std::fs::write(fresh.join("Local State"), "left").unwrap();
        profile(&config, &dir.path().join("run")).unwrap();
        assert!(!fresh.join("Local State").exists());
    }
}
