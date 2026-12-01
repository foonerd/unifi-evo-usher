# A machine that is a satellite

A satellite is a screen that hands a guest a voucher. Any browser can be one. This page is for a machine that is nothing else: a small computer with a touch panel, at a door or on a counter, which starts into the satellite's screen and comes back to it by itself.

`evo-usher-station` makes a machine that. It carries two services:

- **The screen**, `evo-usher-screen.service`: the compositor [cage](https://github.com/cage-kiosk/cage) on the machine's first console, showing one program, the keeper (`evo-usher-station screen`), which keeps a Chromium as a kiosk on the satellite's page.
- **The satellite as a service**, `evo-usher-satellite.service`: `evo-usher-station satellite`, which is adopted once, holds the satellite's secret itself and serves the satellite's page to the screen beside it.

One file tells both what they are to do, `/etc/evo-usher/station.env`, and one command installs it all and brings it to a newer version.

## What it needs

- A machine of amd64 or arm64 with Debian, or a system made from it such as a Raspberry Pi's, or with Fedora or its kin; a screen, with or without touch.
- The unit, reached from the machine over HTTPS.
- From the unit, once, its own authority, where the machine runs the satellite as a service (the usual way, below).

**Tried on a machine:** a Raspberry Pi 5 with the Raspberry Pi Touch Display 2 (7 inch, 720 by 1280, turned by 90) on Raspberry Pi OS of Debian 13, with cage 0.3.1 and Chromium 156 from the system's own sources: version 0.3.32, installed by its installer from the release. Other machines, panels and turns are written from the same rules and are not yet tried.

## Installing, and bringing to a newer version

The release carries the installer, `evo-usher-satellite.sh`. It is fetched and run as root:

```sh
curl -fLO https://github.com/foonerd/unifi-evo-usher/releases/latest/download/evo-usher-satellite.sh
sudo bash evo-usher-satellite.sh --unit https://192.0.2.10:8443 --unit-authority unit-ca.crt --turn 90
```

Each time it is run it:

1. fetches the station's package of the release for this machine, with the release's sums and their signature;
2. checks the signature with the release's public key, which it carries, and the package against the sums; where either fails, nothing is installed;
3. installs what a screen needs beside the package: cage, Chromium, wlr-randr and a typeface;
4. installs the package;
5. writes what it was told into `/etc/evo-usher/station.env`, and leaves every other line of that file as it is;
6. starts the satellite and its screen, or starts them again.

**Run again with nothing said, it is the upgrader**: the machine is brought to the latest release, and what it was told is kept.

```sh
sudo bash evo-usher-satellite.sh
```

| It is told | Which is |
|---|---|
| `--unit ADDRESS` | The unit, by its HTTPS address. The machine runs the satellite as a service, and its screen opens that. |
| `--unit-authority FILE` | The unit's own authority, taken from the unit once. It is kept as `/etc/evo-usher/unit-ca.crt`. |
| `--page ADDRESS` | Instead of `--unit`: the unit's own satellite page, where the unit is reached under a name with a certificate a browser believes. |
| `--turn TURN` | How the screen is turned: `normal`, `90`, `180` or `270`. The touch panel turns with it. |
| `--touch-turn TURN` | How the touch panel is turned, where it is not as the screen is. |
| `--output NAME` | The screen that is turned, where the machine has more than one. |
| `--version VERSION` | The release to install; the latest one otherwise. |
| `--no-screen` | The satellite as a service alone: no compositor and no browser are installed, and no screen is started. |
| `--from DIRECTORY` | The package, the sums and their signature from a directory on the machine; nothing is fetched. For a machine with no way to the releases. |
| `--key FILE` | The public key the sums are checked with, for a release of one's own making. |

The unit's own authority is on the unit as `/var/lib/evo/state/https/ca.crt`; from a unit in a container it is taken with `docker cp usher:/var/lib/evo/state/https/ca.crt unit-ca.crt`. It is a certificate and no secret.

## Two ways to the unit

**The machine runs the satellite (`--unit`).** The usual way, and the one for a unit that shows its own certificate, as every unit does that has no proxy with the site's certificate before it. The service asks the unit over HTTPS and believes it by the unit's authority; it is adopted once, by the code it shows; it holds the secret in a folder only it can read. The screen opens the service on the machine's own address, `http://127.0.0.1:8480/`, so it has no certificate to believe and keeps nothing: every start of the screen is a fresh browser.

**The screen opens the unit's page (`--page`).** Where the unit is reached under a name with a certificate a browser believes, behind a proxy with the site's certificate, the screen can open `https://usher.example/satellite/` itself. The browser is then the satellite: it is adopted, and it keeps the secret in its own files from one start to the next. The satellite as a service is not started.

Either way the screen is adopted as any satellite is: it shows a six-digit code, and an administrator types the code on the page Satellites and says there what the satellite gives.

## What the machine is told

`/etc/evo-usher/station.env` is read by both services. A line is `NAME=value`. After a change, both are started again: `sudo systemctl restart evo-usher-satellite evo-usher-screen`.

| Setting | What it says | Where nothing is said |
|---|---|---|
| `STATION_UNIT` | The unit's HTTPS address. With it the machine runs the satellite as a service. | No service. |
| `STATION_UNIT_AUTHORITY` | The file of the unit's own authority. | The unit is believed by the authorities every browser believes. |
| `STATION_HTTP` | Where the service listens for HTTP. | `127.0.0.1:8480` in the file the package brings: this machine alone. |
| `STATION_HTTPS` | Where it listens for HTTPS. | `off` in the file the package brings. |
| `STATION_SCREEN_URL` | The page the screen is kept on. | The service on this machine, where `STATION_UNIT` is said. |
| `STATION_SCREEN_TURN` | How the screen is turned: `normal`, `90`, `180`, `270`. | `normal`. |
| `STATION_SCREEN_TOUCH_TURN` | How the touch panel is turned. | As the screen. |
| `STATION_SCREEN_OUTPUT` | The screen that is turned, by the name the compositor has for it. | The first one. |
| `STATION_SCREEN_PROFILE` | `kept` or `fresh`: whether the browser keeps its files from one start to the next. | `kept` where the page is the unit's own, `fresh` where it is the service's. |
| `STATION_SCREEN_BROWSER` | The browser's program. | The first of `/usr/bin/chromium`, `/usr/bin/chromium-browser`, `/usr/bin/google-chrome`, `/usr/bin/google-chrome-stable`. |

A setting that is wrong is not obeyed and not hidden: the screen says it, word for word, on its status page, and the log has it.

[`docs/deploying.md`](deploying.md) has the service's other settings, for a satellite that serves more browsers than its own screen.

## Turning the screen, and the touch with it

A panel is built one way up and mounted another. `STATION_SCREEN_TURN` says how the picture is turned, counted as the compositor counts it; which of `90` and `270` is upright depends on how the panel is mounted, and is found by trying.

Two things are done for it, and both come from that one setting:

- **The picture.** cage turns no screen by itself, whatever the machine's own settings say of the panel (a Raspberry Pi's `rotation=` in `config.txt` turns the console and not the compositor). The keeper turns it from inside the session, with `wlr-randr`.
- **The touch.** cage does not turn a touch with its screen: a touch would land where the picture was before it was turned. Before the compositor starts, the service tells the machine's touch panels how they are turned (`evo-usher-station screen prepare`, as root, which writes a rule for the device manager into `/run/udev/rules.d/`). The rule is written anew at every start from the setting, so the setting is the one place a turn is said in.

A panel whose touch is turned already, by the machine's own settings, is said so with `STATION_SCREEN_TOUCH_TURN=normal`.

The status page has a touch check: a touch on it shows a crosshair and where the panel felt it, with a mark near each corner to aim at. The crosshair is under the finger where the touch is turned as the screen is.

## It comes back by itself

- **After the machine is started**, whether or not its network is there yet: the keeper shows its status page, tries the page's machine every two seconds, and loads the page when it answers.
- **After the usher or the network was away.** The satellite's page asks the usher again by itself, every few seconds, and is back within seconds of it. Where the page's machine stays away for three looks in a row, fifteen seconds, the keeper puts the status page in the page's place and loads the page afresh once it is back.
- **After the browser crashed or hung.** The keeper looks at the page every five seconds; when the page crashed, the browser is gone or it has not answered three times in a row, the keeper ends, and the service starts a fresh screen two seconds later.

The status page says what stands between the screen and its page: the address waited for, why it is not reached, the machine's own name and addresses, and for how long. It speaks the usher's eleven languages, in the language of the machine.

What the keeper says is in the log under its name: `journalctl -t evo-usher-screen` (the screen runs in a session of its account's, so the log has it by that name and not by the service's). The satellite's own is in `journalctl -u evo-usher-satellite`, the code it is adopted by among it.

## What runs as what

- The screen runs as the account `evo-screen`, which the package makes: the compositor, the keeper and the browser. It can log in nowhere. One step is root's: telling the device manager how the touch panel is turned, before the compositor starts.
- The browser is spoken to over a pipe of its own that only the keeper holds. No port is opened to it, and it is told to believe no certificate it would not believe by itself.
- The satellite as a service runs as an account the system manager makes for it at each start, with the machine's files out of its reach but for the folder it keeps its secret in.

## Removing

```sh
sudo apt-get remove evo-usher-station     # Debian and its kin; purge takes what was kept as well
sudo dnf remove evo-usher-station         # Fedora and its kin
```

The two services are stopped and no longer started with the machine, and the login is back on the first console. The compositor and the browser stay on the machine until they are removed themselves.

## Proven, and not

- **Proven on every push:** the keeper's rules, with a browser that is none; the keeper with Chrome on its pipe, from before the page's machine listens until the browser is gone; the satellite as a service, adopted and handing out a voucher (`scripts/prove-proxy.sh satellite`).
- **Tried on the machine named at the top**, with version 0.3.32 from its release: the installer; the screen's service from a start of the machine, which waited while the machine had no network yet and then showed the page; the turn by 90; the touch under the finger; the screen adopted on a unit and handing out a voucher, where the screen opens the unit's own page.
- **Not yet tried on a machine with a panel:** the machine running the satellite as a service beside its screen, which is proven on every push without a screen. Turns other than 90, and panels other than the one named.
