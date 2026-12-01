# Changelog

All notable changes to unifi-evo-usher are recorded here. The format follows Keep a Changelog; versions follow Semantic Versioning.

## [0.3.32] - 2026-12-01

- A machine is a satellite: a small computer with a touch panel that starts into the satellite's screen. `evo-usher-station screen` keeps a Chromium as a kiosk on the satellite's page, in the compositor cage on the machine's first console (`evo-usher-screen.service`), as an account of its own. It speaks to the browser over a pipe of its own: no port is opened to it, and it is told to believe no certificate. `docs/satellite-machine.md` has it
- The screen comes back by itself. After a start of the machine the keeper shows a page of its own, with what stands between the screen and its page, until the page's machine answers; a page whose machine stays away for fifteen seconds gives way to that page, and is loaded afresh once it is back; a browser that crashed, is gone or no longer answers is started afresh
- The screen is turned by a setting, `STATION_SCREEN_TURN`: normal, 90, 180 or 270. The picture is turned from inside the compositor's session, and the touch panel is told of the turn before the compositor starts, so that a touch lands where the picture is. Tried on a Raspberry Pi 5 with its Touch Display 2, turned by 90
- The machine runs the satellite itself, as a service (`evo-usher-satellite.service`), and its screen opens that: the service believes the unit by the unit's own authority and holds the satellite's secret, so the screen believes no certificate and keeps nothing. Where the unit is reached under a name with a certificate a browser believes, the screen can open the unit's page instead
- One command installs it all and brings it to a newer version: `evo-usher-satellite.sh`, which every release carries. It fetches the station's package of the release for the machine, checks the release's signed sums and the package against them, installs the compositor and the browser beside the package, writes what it is told into `/etc/evo-usher/station.env`, and starts the services. Run again with nothing said, it brings the machine to the latest release and keeps what the machine was told
- The station's packages carry the two services, the account the screen runs as and the file of settings; neither service is started by the package
- A satellite's page asks the usher again within seconds once it did not answer, not after up to forty
- The status page of a screen speaks the usher's eleven languages
- Proven on every push: the keeper with Chrome on its pipe, from before the page's machine listens until the browser is gone; and the installer on a machine with its own system manager, amd64 and arm64, where it refuses a release that is not signed with its key, makes the machine a satellite beside a unit, and keeps what the machine was told when it is run again. The screen itself is not started there: it needs a console and a panel

## [0.3.31] - 2026-12-01

- A satellite's screen is whole on a panel that lies down, as a kiosk's does. A voucher was higher than a panel of 1280 by 720: its symbol was cut off at the top and the page was scrolled. On such a panel the symbol a phone joins by stands at the left, and at its right the logo, the network's name, the code and what is done with the voucher; the keypad has its keys at the right and what is said of the PIN at the left; the voucher types stand side by side, as many in a row as there is room for. The measures of every view follow the panel's height as well as its width, down to a panel of 800 by 480
- A view that is still higher than its panel, for a long text, many voucher types or a panel lower than any it is laid out for, is drawn smaller by as much as it takes: nothing is under the panel's edge, and nothing is scrolled to
- The code of a voucher is one line on every panel; broken in two it read as two codes
- Proven on every push, in every view of the screen, on panels of 1280 by 720, 1280 by 800, 1024 by 600, 800 by 480 and 640 by 360 lying down, and of 720 by 1280 and 400 by 800 standing

## [0.3.30] - 2026-11-30

- A satellite as a service takes ports 80 and 443 on every kernel. `packaging/docker/satellite.yaml` asked the kernel to let the image's account take them, a setting a kernel older than 4.11 does not have, a Synology's DSM 7.4 among them, where the satellite did not start. It runs as root with the one capability to take those ports and no other, on a root it cannot write to, and keeps its secret and its certificate in a volume of its own at `/var/lib/satellite`. A satellite set up from the file of 0.3.29 is set up anew from this one and adopted again
- The proof of the satellite, `scripts/prove-proxy.sh satellite`, runs it under the rule of such a kernel: no account but root takes a port below 1024
- An advisory against a library that evo-core builds on, RUSTSEC-2026-0620 in curve25519-dalek, is recorded in `.cargo/audit.toml` with why none of the usher's programs holds the code it is about: that code is built in by a nightly compiler alone, and the usher is built by the stable one that `rust-toolchain.toml` names

## [0.3.29] - 2026-11-27

- A satellite runs as a service, on an address of its own, where a site has no screen of its own for it: `packaging/docker/satellite.yaml`, the usher's own image run as `evo-usher-station satellite`, on ports 80 and 443 of a macvlan address. It is adopted once, by the code it shows in its log and on its page, and every browser that opens its address is then that satellite, with nothing given to the browser that lets anyone in. It passes on to the unit the satellite's screen and nothing else, and asks the unit over HTTPS, believing it by the unit's own authority. On HTTPS it shows the site's certificate from files, or one it makes itself. Two satellites are two projects of the file
- The image carries `evo-usher-station` beside the steward
- A voucher type is renamed. Edit takes another name; the type keeps its place, whether it is enabled and whether it is the default; what the unit holds set aside for it goes with it; and the satellites it was given to give it under its new name. Vouchers made before keep the old name as their note on the controller. A name another type has is refused in words. Before, the name could not be changed
- Three texts of the face are new or reworded, in all eleven languages

## [0.3.28] - 2026-11-25

- A voucher is put on paper. The usher draws a label with the network's name, the code, what the voucher gives, the site's name and the symbol a phone joins an open network from, and sends it to a printer in the printer's own language: no driver, no spooler and no browser's print dialog stands between the two
- A site has as many printers as it needs, each with a name and a place. A printer hangs on a USB port of the unit, where it is known by what it told the unit of itself and found again wherever it is plugged in; or stands on the network; or is simulated, taking a label and showing it, for trying the usher with no printer at hand. The page Printers, an administrator's, keeps them: it adds, changes, switches off and removes a printer, asks one how it is, and prints a specimen on it
- Each point of issue, the unit's counter and every satellite, is given printers in order. The first is where its labels go; the others are where a label goes when the first is away or reports trouble, and the answer says where the label came out and which printer did not print, and why
- Print stands with a voucher wherever its point of issue has a printer: at the counter, with a choice of printer that the browser remembers where there are several; on a satellite's screen, which prints the voucher it handed out itself, once; and on the page Vouchers, for a voucher handed out in the last half hour. A printer's own trouble is said in words: the cover is open, no paper is loaded
- A satellite is told which printers it prints on where it signs in and where it says it is there, as `printers`, and asks `printing.labels` `print_here` for its own voucher: `docs/satellite.md` has the request, its answers and its refusals. A page of an earlier version goes on as it did
- Three printer languages are spoken, and a printer's type is chosen: Brother QL raster, as before; ZPL, with generic types by resolution and head width, Zebra's ZD421, ZD621, GX420t, GX430t and GK420d, and Brother's TD-4420TN and TD-4520TN; and ESC/POS, with generic types for 80 mm and 58 mm paper by their dots across, Epson's TM-T20II, TM-T20III and TM-T88IV to TM-T88VII, and Star printers in their ESC/POS mode. Every type is written from its maker's documents and held to them by tests, and says so: none has printed yet
- What a printer speaks is never guessed by sending it something, for a word of one printer language is a command of another: a printer nobody has said the language of is sent nothing. `evo-usher-station` takes `--speaks` and lists the printers on its machine's USB ports with `printer found`; `printer status` and `printer test` over TCP now name the language or the model
- A printer whose labels come out upside down as they are read is said to print the other way round
- A label for a network that is not open has no symbol: its lines have the label to themselves
- A TCP line to a printer is hung up in order. Closed with something of the printer's unread on it, the line was reset, and the reset could take the end of a label with it
- The counter remembers what it handed out in the last half hour, whole, so that a voucher is printed after it was shown, also while the controller is away. It is kept in memory and nowhere else: a voucher's code is still written to no file of the unit
- A demo has a simulated printer on its counter
- The face has 191 new texts, in all eleven languages

## [0.3.27] - 2026-11-23

- What is done with a voucher stays in view. In the list of the controller's vouchers the buttons of a row stay at the edge of the list's box however wide the list is, and what is moved under them fades at that edge. Before, a list that was wider than its box had to be moved sideways before Revoke was seen, and nothing said that it was there. The list of voucher types keeps its buttons in view in the same way
- The limits of a voucher are broken into lines where they are long, and no longer make the list wider than the screen it is on
- On a narrow screen the buttons of a row stand under one another, and take two fifths of the list's box at most where they fit in that
- What a satellite asks of a unit, and what it is answered, is written down as a contract for whoever writes a program that is adopted as one: `docs/satellite.md`
- No text of the face changed: the eleven languages stand as they stood

## [0.3.26] - 2026-11-23

- A page calls its line joined once the steward has said that what happens is told on it, and not when it has only asked: what the counter said between the two reached nobody, and a page that was looked at then took a new voucher type up half a minute later, by asking, where it takes it up at once
- A page lets the line of whoever was signed in before go the moment another person signs in or the person signs out, and asks for a line for whoever is signed in now at once. Before, it kept the old line, and called it joined, for up to half a second
- A page takes what the site is from the answer that was asked for last. More than one part of a page asks; an answer that was asked for earlier and came later put back what had changed in between, so that the bar could wear a logo that had just been removed until the page next asked
- All three showed on a machine with four processors, as the ones a release is built on are, and on neither one processor nor many: the release of 0.3.25 was not built for it, and 0.3.25 is in this release
- No text of the face changed: the eleven languages stand as they stood

## [0.3.25] - 2026-11-23

- Wrong tries that are sent at the same moment are counted as wrong tries in a row are. A try at a password, a PIN, the unit's code or the passphrase of a file is refused or counted before anything is checked, under one lock, so five are checked and the name is held for the rest, however many arrive together. Before, every try that arrived before the fifth wrong one was written down was checked: of forty sent together all forty were, so tries sent at once outran the hold, and a short PIN could be guessed far sooner than five tries in a quarter of an hour allow. A unit that anyone it is not meant for can reach is updated
- No more than thirty-two checks wait for their turn at a time. One more is answered 503 `no_session` with `Retry-After`, and is not counted as a try. What is typed at a protected satellite, and the password an administrator is asked for again, are checked at a door of their own: a crowd at the sign-in form keeps neither waiting
- Nobody lifts a hold by trying names. The tries at names nobody has are forgotten first where room is needed, and what was tried at somebody's password or PIN, at a satellite's PIN, at the unit's code or at a file is never forgotten early. Each of those is counted by itself: no name that is sent is a satellite's PIN, and a name longer than a name can be is nobody's and lifts nothing from the name it begins with
- A screen that shows a code keeps it. Where 256 screens wait to be adopted, one more is given no code and asks again by itself, answered 503 with `Retry-After`; before, the screen that had waited longest lost its code to make room, so asking for codes could keep every screen from being adopted
- What the usher's own routes take is sent as `application/json`, and is refused with 415 otherwise. A screen asks for its code with an empty object. A screen that waits to be adopted, and whose page was opened before the update, is loaded anew once; every other page and every program that asks as the pages ask goes on as it did
- What a page of another site has a browser ask is refused with 403 `from_another_site`: a request that changes something and that the browser marks `cross-site` or `same-site` (Fetch Metadata). The usher keeps no cookie, so such a page could never ask in a person's name; it can no longer set up a unit nobody has set up, or try names, through the browser of somebody on the unit's network
- Every answer says how a browser may use it: `X-Frame-Options: DENY` and `Content-Security-Policy: frame-ancestors 'none'`, so that no page lays the usher's pages under its own; `X-Content-Type-Options: nosniff`; `Referrer-Policy: no-referrer`. How long a browser insists on HTTPS is the site's proxy's to say
- The line of happenings counts as the line however its name is spelt in the address, as the request of a shelf does
- A file a unit is to be set up from is kept as the text it came as until its sealed part is read off it, and nothing else of it is built in memory: a unit nobody has set up no longer makes of a long file many times its length
- One person has a hundred sessions at a time, and one satellite as many. One more ends the one whose time is up soonest
- An administrator is told which usher the unit runs: `/usher/v1/me` carries `runs`, with the version and the commit it was built from. Nobody else is told, and nobody who has not signed in
- `scripts/go-live.sh` is the check of a unit before a site goes live with it. It asks the unit as an administrator's browser does whether everything a guest's voucher takes is in place: that it is a unit and no demo, set up, which version it runs, the controller and what it is believed by, the network, the voucher types and the default, the people, the satellites and when each was last seen; and it hands out one voucher of the default type, finds it on the controller and revokes it again. It needs curl, jq and base64, keeps the password and the session off every command line, and ends with 0 where nothing failed. Tests run it against a unit that is ready, one with nothing set, and a demo
- `scripts/prove-proxy.sh` has a case `update`, run on every push: a unit of the newest release is set up, updated to this version, and put back to that release, on the volume it has. Its people sign in with what they had, its voucher types and its site stand, a screen protected by a PIN hands out a voucher with the secret and the PIN it has, and the record keeps the hand-outs of both versions
- The lock file is lifted for advisories published against versions it named: `rustls` to 0.23.46, `rustls-webpki` to 0.103.17, `webpki-roots` and `webpki-root-certs` to 1.0.12, `quinn-proto` to 0.11.19, `quinn-udp` to 0.5.16, `time` to 0.3.55, `url` to 2.5.9, `tokio` to 1.53.3 and `rustix` to 1.1.6. evo-core stands as it stood, on the commit `d1962a2`
- The lock file is held against the advisories of RustSec by a workflow of its own, `advisories`, on every change of it and once a week. Seven advisories against two libraries evo-core builds on, `zip` and the SQLite in `libsqlite3-sys`, are taken as they stand until evo-core names patched versions: `.cargo/audit.toml` lists them and says why no caller reaches either
- The manual has a page for the day a site starts to depend on the usher: what is in place before, the check, the copy that is kept, a newer version and the way back, and what is watched afterwards
- An issue is opened by a form: one for something that does not work, which asks for the version, how the unit is run, what stands before it and what the screen said; one for an idea; and one for a better translation. A flaw in security is led to the private report, and the manual's page on what to do when something does not work is offered first
- No text of the face changed: the eleven languages stand as they stood

## [0.3.24] - 2026-11-23

- Everyone signs in once more after the update, and once only: a session made by an earlier version is not kept. The people, their passwords and PINs, the satellites, the voucher types, the site and everything else a unit keeps are as they were. A satellite comes back by itself, with the secret it holds
- A unit needs its listener to start. A steward that is not told where to listen, with `EVO_HTTPS_LISTEN_ADDR`, or that cannot listen there, ends with an error and a status other than 0 and says why; it no longer runs with nothing to reach it by. The service file, the image and the scripts name the address, as before
- The usher stands on evo-core 0.1.13.2 as its tag stands now. `Cargo.lock` names the tag's commit, `d1962a2`, and `scripts/check.sh` holds the lock to it
- A session is made good for asking a shelf, under evo's capability `request`, and for what the requests of its role declare, and for nothing else: a front desk's for `voucher_issue`, a satellite's for `voucher_default`, and for `voucher_named` where it was given types of its own. An administrator's is good for `plugins` and `network_admin` as well. No session but an administrator's is good for the plugins as such
- Every request of the usher's plugins declares the capability it asks for. Reading what the site is called, `site.settings` `get`, and how many vouchers are set aside, `stock.reserve` `count`, ask for `voucher_issue`, where they asked for nothing; handing a voucher out, `hand`, `hand_default` and `hand_type`, is declared as a write, where it was a step-up. A program on the unit that has shown no capability over the client socket is told neither any more, and a satellite is told what the site is called where it says that it is there, by `/usher/v1/satellite`, and no longer by the site's shelf
- A refusal of a plugin carries the values it speaks of beside its code, each under its name, as a refusal of the usher's own routes does: `error.details.values`. A screen says them in its own language
- What the plugin on another shelf refuses the counter, the counter gives on as it was given: under that plugin's own code, with its values and in its class. A voucher the controller will not make on a type's terms is refused under `terms_outside`, with the term, where it was refused under `controller_as_asked`. The codes that name a shelf, `controller_as_asked`, `controller_for_now` and those of the network and the reserve, stay for what reaches the counter with no code
- The front desk hears when its offer changes. The counter emits an event, `offer_changed`, when a voucher type is defined, deleted, enabled, disabled, made the default or put in another place, and when a voucher is assigned; the page Counter takes the new offer up at once, on an administrator's screen as on a front desk's. It asks again every thirty seconds as well, while it is looked at, and leaves the screen as it stands where nothing changed
- A person at the front desk is let open the WebSocket. What is heard on it is what the person's role may read: an administrator hears what happens to the plugins and to the face, and what the counter says; a front desk hears what the counter says, and nothing else of the unit. A satellite has no line
- The bearer a line is opened on reads and does nothing else: it is made with each capability at the rank of a read, is good for a minute, and asks no shelf
- `/usher/v1/stocked` tells who has signed in what is stocked for the counter's page: the one shelf, the counter on it, and the kind it is drawn with. The page of a person at the front desk is drawn from it; evo's own `describe_ui_stockings` is an administrator's
- The shell asks which theme is active as the door asks which shell is: with nothing presented
- A session that ends before its time is up, by signing out, a new password or PIN, a person removed, or a satellite disabled, removed or given other types, is told to evo, which takes its bearer no more by itself and says so in its list of bearers. The usher's gate refuses it from the moment it ends, as before
- evo lists every bearer it makes with what made it. A session's is listed under `local socket mint`, a line's under `a line of the usher's`, each with the reason the usher gave
- The unit's keeper asks a shelf with the unit's own bearer, on a unit that is first started with this version: evo makes that bearer good for what the usher's plugins declare. A unit that was first started with an earlier version keeps the bearer it was given then, and its keeper goes on asking a shelf with a bearer the usher makes for it, as before; nothing needs doing. `evo-usher-steward auth rotate-token-key`, run with the steward stopped, has the unit's own bearer made anew at the next start: every bearer from before is then refused, and everyone signs in once more
- evo's listener closes a connection that asks nothing within ten seconds, and holds 64 such connections at most. `scripts/prove-proxy.sh` asks on every one of the two thousand connections it holds, and `scripts/measure-screens.py` on every one it opens
- `scripts/prove-proxy.sh` hears the counter's event over the WebSocket, as an administrator and as a person at the front desk, and holds a front desk and a satellite to what each may ask of evo itself; `scripts/prove-unit.sh` asks what is stocked as a front desk asks it
- A page lets the line of whoever was signed in at it before go at once when another person signs in, and joins a line for them without waiting for the old one to close: until the far end had answered that closing, which could take until something next happened on the unit, the new person's page heard nothing as it happened. How its line stands is kept on the page, as `data-line` on its root: `joined`, `down` or `none`
- A connected screen costs a unit about 50 KiB of memory, where it cost about 0.6 MiB: on evo-core's tag as it stands now a connection no longer holds a route table of its own. Measured again with a thousand screens and with 4096: 62 MiB and 203 MiB, where they were 610 MiB and 2.4 GiB. `docs/deploying.md` has the table as measured on this version
- A compiled Python file that 0.3.23 carried beside `scripts/measure-screens.py` is taken out, and none is taken in again
- All of it in the eleven languages

## [0.3.23] - 2026-11-21

- A unit gives its settings as one file, a profile: the voucher types with the default and what is not enabled, and the site's name, time zone, language and logo, in the clear, with no secret and nothing of one unit's own. "Export the settings" on the page Site, and `/usher/v1/export`
- A profile is applied to a unit that runs, by an administrator: "Apply a profile" on the page Site, and `/usher/v1/apply_profile`. The page says what the file holds before anything is done. Every setting is taken by its owner under the owner's rules; settings are added and set, nothing is taken away, and what an owner refuses is answered beside what was applied
- A unit that is started with `USHER_PROFILE` naming a profile's file applies it before it answers anyone, once for each file: what an administrator changes afterwards stays through a restart, and a file that is another is applied when the unit next starts
- A unit is moved to another machine by one file. "Export everything" on the page Site asks for a passphrase and for the administrator's password once more, and gives everything the unit keeps, sealed with Argon2id (64 MiB, three passes) and ChaCha20-Poly1305: the people, the satellites with their logos, the controller and the key to it, the network, the vouchers set aside, the record of hand-outs, and the authority the unit's certificate is signed by
- A unit nobody has set up is set up from such a file: "Set up from a file" on the form a unit is set up by, and `/usher/v1/set_up_from_file`, with the unit's code at the extended level. The file is checked whole before any of it is written, is put aside, and the program starts again by itself, in its own place, as the unit that was moved: its people sign in as before, and a satellite exchanges the secret it holds for a new session and goes on, with nothing done at the screen
- A wrong passphrase is refused with 403 `wrong_passphrase` and held as a wrong password is; a file of no usher's, one a later version made, one that is damaged, one with no unit or no administrator in it, and any file on a unit that is set up, are refused and change nothing, each under a code of its own. A demo's file is taken in by a demo only, and a unit's by a unit only
- The satellites are told of a site and of voucher types a profile set with what they ask next
- Whoever is refused for who they are is refused before what they sent is read. What they sent is now let go by, so that the connection it came on is fit for the next thing asked on it; where it is longer than 64 KiB the connection is closed, and over HTTP/1 the answer says so with `Connection: close`. A client that kept the connection lost the next thing it asked on it
- The nginx example passes a file of up to 80 MiB on to the unit, where nginx passes one megabyte unless it is told more
- `scripts/try.sh` and `scripts/try-image.sh` take `USHER_PROFILE` from their environment, and the service file says how an installed unit is started with a profile
- `scripts/prove-proxy.sh` has a case `move`: a unit is moved from one volume to another by its file and starts again in its container by itself; in every case a file of two MiB reaches the unit. `scripts/prove-unit.sh` moves an installed unit, which starts again as the same process of its service
- How many screens a unit carries is measured, and `scripts/measure-screens.py` measures it anew: a thousand satellites, and 4096, which is the most a unit keeps, each on a connection of its own, asking as a satellite's page asks. `docs/deploying.md` has the table: a screen answered within a few milliseconds, the processor all but idle, every screen answered again within ten seconds of a restart, and about 0.6 MiB of memory for each connected screen
- The README opens for someone who has a front desk and a UniFi network: what the usher is in one line and two pictures, the demo's one command, why it is wanted, what it gives, the usher in its sizes from one machine to a building full of screens, how it works, where to start, how it is kept safe, and where it stands. The reference follows under a heading of its own
- The image is published as `latest` as well: a workflow lays that tag on the image of the latest release, for both architectures and without building it again, when a release is made public, and on no pre-release. The one command on the README's front page names it, so that it works as it stands; a unit that is kept names its version, as before
- All of it in the eleven languages

## [0.3.22] - 2026-11-21

- A unit can be tried with no UniFi controller. Started with `USHER_DEMO=1` in its environment it is a demo: the usher complete, with a simulated controller in the place of a controller, started in the steward's own process on the loopback address, with a certificate and a key made for that start. One command runs one from the image: `docker run --rm -p 8443:8443 -e USHER_DEMO=1 ghcr.io/foonerd/unifi-evo-usher:<version>`; `scripts/try.sh`, `scripts/try-image.sh` and `packaging/docker/compose.yaml` pass the variable on
- A demo comes with the guest network chosen and three voucher types, one the default and one with days to choose, where it has none, so its counter and its satellites hand a voucher out at once. No name and no password come with it: it is set up as any unit
- A demo says that it is one: a band under the bar on every page, on the forms a person comes in by and on a satellite's page, which nothing puts away; a line on every voucher shown to a guest; the page Controller; `demo` in `/usher/v1/state`; and the log
- A demo is given no other controller: the request that sets one is refused with 403 `demo_controller`
- A demo never becomes a unit, and a unit never a demo. The first start as a demo writes a mark beside the people; files with the mark are started as a demo only, files the steward has started on without it as a unit only, and the program says why it refuses and ends with 2 before anything is opened. A value of `USHER_DEMO` that is mistyped stops the start
- The simulated controller is part of the steward as it is released, where it was part of the tests alone. It takes a key made at random at every start where it took a fixed one, keeps the newest ten thousand vouchers, and makes a demo's vouchers at the moment they are made. No library came into the release with it
- The README opens with what the usher is in three lines, one picture and the one command; the manual's first page and its quick start lead to the demo the same way
- `scripts/prove-proxy.sh` has a case `demo`: a unit started as a demo hands out a voucher at the counter's request and by an adopted screen, with nothing set up but its administrator; it refuses another controller; and a demo's volume and a unit's are each started as what they are, and as nothing else
- The Compose files, those of the four proxy examples among them, pass `USHER_DEMO` to the unit, and `scripts/try.sh` and `scripts/try-image.sh` take it from their environment
- All of it in the eleven languages

## [0.3.21] - 2026-11-21

- An administrator who can no longer sign in, and has no other administrator to set them a new password, is given one on the unit itself: `evo-usher-steward --reset-password <name>`, run by whoever keeps the unit, as root or as the account the steward runs as; in a container with `docker exec`, `docker compose exec` or `kubectl exec`. The password is typed twice and not shown, or read as one line where there is no terminal; it is held to the unit's level and written nowhere. The running unit takes it up at once: the new password signs in, the old one does not, and whoever was signed in as that administrator is signed out. There is no route for it and no page, and it is for administrators alone
- A new password or PIN lifts a hold for wrong tries at once, whether it is set on the page People or on the unit itself
- A file of people that is there and cannot be read, or is not a file of people, is no longer taken for a unit nobody has set up. Nobody is let in on it and nobody sets the unit up over it: signing in and setting up are refused with 503 `people_unread`, `/usher/v1/state` says `people_unread`, the form says so, and the log names the file and why once. The unit mends itself the moment the file reads again
- The unit sends every file of the face with `Cache-Control: no-cache`, so a page opened after an update is made of the new files, with no cache to clear
- The form to sign in names the new way out of a forgotten password, where it named setting the unit up anew
- `SECURITY.md` says how a flaw is reported
- A satellite is unlocked or protected. Protected, it gives a voucher for a PIN typed on a keypad on its screen, for each voucher. The administrator says which, and types the PIN, in the form a screen is adopted by, and changes either at any time; a protected satellite that is changed with no PIN typed keeps the one it has. The PIN is the screen's own: it is held to what a typed PIN of the front desk's is held to, kept as an Argon2id hash, judged by the unit's gate and taken off the request before anything behind the gate is given it. Five wrong PINs in a row hold it for fifteen minutes, and a new one lifts the hold. The screen learns that it is protected with what it asks every half minute, on the session it has. A satellite whose record does not say that it is unlocked is taken for protected. Refused under `satellite_pin_required`, `satellite_pin_wrong` and `satellite_pin_held`
- A protected satellite can be given voucher types of its own, ticked from the types on offer that have nothing to choose; its screen shows a button for each, with what the type gives. Every other satellite gives the default type, as before. The counter has a request for a type that is named, `hand_type`, under a capability of its own, `voucher_named`, which only the session of a protected satellite with types is made with; the gate holds such a satellite to the types it was given and refuses any other with 403 `satellite_type_not_given`. Types on an unlocked satellite are refused with `satellite_types_unlocked`, and are not given where a file was changed by hand
- A satellite wears the site's logo or one of its own, given where the screen is adopted and changed or taken away at any time. The screen shows it large above its button, on a plate where the page would swallow it, and with a logo of its own shows no name of the site. A screen is told a stamp of the logo it wears with what it asks every half minute, and fetches the picture, from the new route `satellite_logo`, only when the stamp is another; the site's logo reaches a satellite the same way. A satellite's logo is kept as a file of its own under `satellite-logos/` beside `satellites.json`
- A logo is chosen as any picture a browser shows, of any size, on the pages Site and Satellites: PNG, JPEG, WebP, GIF or SVG. The page shows it with a frame to crop it by, moved and sized with a mouse, a finger or the arrow keys, trims its empty edges at the press of a button, and makes what is in the frame small enough before it is saved: a PNG of 1024 by 512 pixels and 256 KiB at most. The unit checks what it is sent as before
- A screen that is looked at again, or is back on the network, asks the unit at once and does not wait for its half minute
- The counter refuses to hand out a type that is not enabled, whoever names it, as it refuses one that is not there; the page did not offer such a type, and the counter gave one to a request that named it
- A count of none is said in Portuguese as Portugal says it, "0 vouchers": the browser was asked for the bare tag `pt`, which it takes for Brazil's, where none is said as one
- What is too long to be read to its end is refused on a connection that is then closed, and over HTTP/1 the answer now says so with `Connection: close`: a client that kept the connection lost the next thing it asked on it
- The guide to translating, the README and the manual ask whoever reads a language to put right a text that reads wrong in it, and say how
- All of it in the eleven languages

## [0.3.20] - 2026-11-20

- A satellite: a screen with nobody signed in at it, which gives a guest a voucher of the default type at the press of one button, the code, the QR symbol and the network, shown for a minute. Its face is a page of its own, `satellite/` in the UI root, opened in any browser, the unit's own among them; the language is chosen first on it
- A screen is adopted by a code. One that is not adopted shows a code of six digits, good for twenty minutes; an administrator types it on a new page, Satellites, and gives the screen a name and where it stands. The screen keeps a secret of its own, which the usher keeps as a SHA-256 hash, and exchanges it for a session of twelve hours, which it renews by itself
- What a satellite may ask is held twice: its session is made with one capability, `voucher_default`, which the counter declares on a new request, `hand_default`; and the usher's gate lets it ask only that, the site's settings and its own routes, and refuses the rest with 403 `not_for_satellite`, the WebSocket among it. It asks the usher again every thirty seconds, which tells the usher when it was last seen
- A satellite hands out twenty vouchers in an hour and no more, unless the administrator sets another number for it; over it, it is refused with 429 `satellite_hour_full` and says so on the screen
- The page Satellites, before People: adopt a screen; the list with each screen's name, where it stands, when it was last seen and what it handed out this hour; switch one off and on, change it, remove it. Removed, its session ends at once
- The record of hand-outs and the list of vouchers name the screen a voucher was handed out at
- The routes that look after the people and the satellites refuse whoever is not an administrator by themselves, as well as the gate does
- A person whose role is none the usher knows, from a file changed by hand, is given the least a person is given, at the gate and in their session, where they were given an administrator's
- The archive, every package and the image carry the notices of the libraries of other authors the programs contain, as `THIRD-PARTY-NOTICES.txt`: every library with its version, and each licence once. `scripts/notices.sh` makes the file with cargo-about, `scripts/check.sh` holds it to what `Cargo.lock` names, and `about.toml` lists the licences that are taken. The proofs find it on an installed unit and in the image
- All of it in the eleven languages. The proofs adopt a screen, behind every proxy and on an installed unit, and hold it to what a satellite may ask

## [0.3.19] - 2026-11-20

- A person is an administrator or works the front desk. The front desk hands out vouchers and does nothing else: the Counter is its one page. People from before are administrators
- The front desk signs in with a name and a PIN. The usher makes the PIN at random, six digits, or eight at the extended level, and shows it once to the administrator who adds the person; it is kept as an Argon2id hash, and five wrong tries hold the name as they do for a password. An administrator makes a new PIN, which signs the person out everywhere. The form says "Password or PIN"
- An administrator can also set a front desk person's PIN by hand, over the one they have: "Set a PIN" on the page People, and `/usher/v1/set_pin`. A PIN that is typed is digits only, six to twelve of them, eight at least at the extended level, and is refused where it is one digit or one group of digits repeated, or digits that count up or down, each under a code of its own (`pin_not_digits`, `pin_too_short`, `pin_too_long`, `pin_repeats`, `pin_runs`). It is kept as a made one is and signs the person out everywhere
- What the front desk may ask is held twice: its session is made with `plugins` and the new capability `voucher_issue`, which the counter declares on `offered` and `hand`, so evo refuses it the rest; and the usher's gate lets it ask only what the Counter page asks, and refuses everything else with 403 `not_for_front_desk`, the WebSocket among it. Its page asks again every thirty seconds
- The record of hand-outs names who handed each voucher out: the person signed in, or the unit's keeper. The gate writes it on the request, over whatever the caller wrote; the list of vouchers shows it. A record from before has no name and still reads
- `/usher/v1/add_person` takes a `role` for a new person and answers a front desk person's `pin` once; `/usher/v1/people` lists each person with their role; `/usher/v1/make_pin` makes a new one; `sign_in` and `me` answer the role, and `me` the fewest and the most digits a typed PIN has
- Everyone is signed out once when a unit is updated to this version: a session from before lacks the capability the counter now asks for
- When a session ends, the page behind the form to sign in is hidden, where it stayed in view, dimmed
- All of it in the eleven languages

## [0.3.18] - 2026-11-20

- The face speaks eleven languages: English, German, Spanish, French, Italian, Japanese, Dutch, Polish, the Portuguese of Portugal, Russian and Chinese in simplified characters. Every language has every text; Polish and Russian have the forms their counts take
- Whoever stands at a screen chooses the language before anything else: the list of the languages stands before the fields of the forms a unit is set up and signed in to by, where it stood under them, and in the bar on every page as before
- A screen speaks the language last picked on it, and English where none was: the site's language, which is English unless an administrator saved another or the unit was given one as `USHER_LANGUAGE`. A browser's own language no longer goes before the site's unless an administrator ticks the box on the page Site: `follows_browser` is `false` where it was not set, where it was `true`. A unit on which the page Site was saved under 0.3.17 keeps the box as it was saved then

## [0.3.17] - 2026-11-19

- The face speaks more than one language. Every text it shows comes from one file for each language under `lang/` in the shell's directory, found by a key, with the values it speaks of by name and a form for each count a language tells apart; what a language has no text for is said in English. English and German come with it. Numbers, dates and times are written as the language writes them
- A site has a language, and a switch for whether each browser's own language goes before it, which it does unless an administrator says otherwise. Both are on the page Site, in `site.settings` (`get` and `set` gain `language` and `follows_browser`), and told by `/usher/v1/state` for the forms to speak before anyone has signed in. `USHER_LANGUAGE` gives a unit its language from its first start, in every Compose file, in `.env.example` and as a comment in `evo.service`
- A person picks a language in the bar and on the forms a unit is set up and signed in to by; the pick is kept on that browser. Which language a screen speaks: the pick, else the browser's own where the site follows browsers, else the site's, else English
- What the usher refuses, it refuses under a code that stays the same from release to release, as the refusal's subclass, with its words in English beside it; the usher's own routes carry the values a refusal speaks of as `details.values`. The face says a refusal in its own language by the code. A plugin's refusal arrives as its own words, without evo's prefix before them. A new crate, `crates/why`, is the one place a refusal is made
- The texts of the pages are reworded for whoever uses them. A voucher is "set aside" where it was "assigned for hand-out", "held" or in "the reserve"; a voucher is "made" where it was "minted"; the page Controller says "Check the address", "Connecting to it", and of a certificate that an authority "confirms" it or that its fingerprint "was compared"; a part that cannot be shown says so in a sentence
- `docs/translating.md` says how a language is added. A test holds every language to the keys, the values and the counts of the English file, holds every key the scripts use to a text and every text to a use, and finds text that is written into a script
- The steward raises its limit of open files to 65536 when it starts, or to as much of that as it is allowed, since every screen joined to a unit holds a connection. `evo.service` sets `LimitNOFILE=65536`, where the service may change no limit of its own, and every Compose file sets `ulimits`. `scripts/prove-proxy.sh` holds two thousand connections on a unit at once and is answered on the first, on the last and on one more; `scripts/prove-unit.sh` reads the limit of the running service
- Fixed: signing out takes the page off the screen before the usher is told, and nothing that arrives late for the session that ended is drawn. The form to sign in could stand, for an instant, over the page of whoever had just signed out
- A build for development carries line tables and no more of a debugger's information, which halves what every build leaves on disk
- `scripts/try.sh` and `scripts/try-image.sh` pass `USHER_SITE_NAME`, `USHER_TIME_ZONE` and `USHER_LANGUAGE` on to the unit they start

## [0.3.16] - 2026-11-19

- A site has a name, a logo and a time zone. A new plugin, `org.evoframework.usher.site`, stocks a new shelf, `site.settings`, with the requests `get`, `set`, `put_logo` and `remove_logo`; its shape is written down under `schemas/org.evoframework.usher/site/`. A name is 64 characters at most; a logo is a PNG file of at most 256 KiB and 1024 by 512 pixels, read as far as it takes to know that it is whole, and kept as given
- A page Site, before People: the name and the time zone in one form, and the logo, shown on a dark and a light ground before it is saved
- The face wears a site's name and logo in the bar, in the browser's tab, on the forms a person comes in by and above the voucher shown to a guest
- Every time the face shows is written in the site's time zone by one helper, with the zone's short name where it is not the browser's own
- `USHER_SITE_NAME` and `USHER_TIME_ZONE` in every Compose file and in `.env.example`, and as comments in `evo.service`: a unit's first name and time zone, until they are saved on the page
- `/usher/v1/state` also answers the site's name and logo, for the forms to wear before anyone has signed in; nothing else of the site is told without a session
- `scripts/prove-proxy.sh` and `scripts/prove-unit.sh` prove the name told before signing in, the first values, and what was set kept through a restart
- `docs/deploying.md` has a section on the site; "What there is no setting for yet" keeps the language and the time zone of the unit's own log
- A test steward that has not ended a minute after it was told to stop fails its test, and holds the run no longer

## [0.3.15] - 2026-11-19

- The pages say what they mean to whoever uses them, and no longer name the steward. The line in the bar says "Connected", "Connecting..." while it is not yet, and "Connection lost. Trying again." where it was "Joined to the steward." and "The steward does not answer. Trying again."; a part that is being asked for says "Loading..."; a page with nothing on it says "There is nothing to show yet."; what is said of the controller's key names the usher as where it is kept

## [0.3.14] - 2026-11-19

- `evo-usher-steward --healthy` says whether a unit is up: 0 where the steward answers on its socket and its HTTPS listener takes a connection, 1 and one line that says which fails where not. The image and every Compose file ask it, and the proxy of each example is started only once the unit is up
- `packaging/docker/compose.yaml` is complete: a name, a restart policy, the health check, thirty seconds to stop, a bound on Docker's log. `packaging/docker/.env.example` names every variable the Compose files read, and a test holds it to them
- `docs/deploying.md` leads with the `.env`, lists every variable, and says what there is no setting for yet: the time zone and the language
- The proof starts every unit with `--wait` and finds its container healthy

## [0.3.13] - 2026-11-19

- People sign in with a name and a password they can remember. Pairing a browser with a code is gone, and evo's own pairing is closed: nothing of the steward's is asked without a live session, but for the face's files, the unit's state, setting a new unit up, signing in, and which shell is active
- Whoever opens a new unit first sets it up and is its first administrator. A unit updated from 0.3.12 has nobody and is set up the same way; everything else it keeps stays as it was
- A page People: add a person, set a new password, remove one, change your own. A new password and a removal sign that person out everywhere at once; the last administrator is not removed
- A password is 12 characters or more and nothing else is asked of it; it is kept as an Argon2id hash. Five wrong tries in a row hold a name for fifteen minutes, and an unknown name is answered as a wrong password is
- `USHER_SECURITY` chooses the level, `standard` or `extended`; a mistyped level stops the start. At the extended level setting up takes the unit's code, a password is 16 characters or more, a session lasts eight hours, and no browser is kept signed in. `packaging/docker/extended.yaml` runs a container at it
- A session lasts twelve hours, or thirty days on a browser the person asks to be kept signed in on; it is kept for the browser's session unless that is asked. It is good for the usher's pages and not for the steward's own administration, and the line a page hears on is opened on a bearer good for hearing only
- A lost password: whoever has the unit's files takes the file of people away, and the unit asks to be set up anew, at once
- The steward names where evo keeps its HTTPS state wherever a unit is started, without which a revocation was forgotten at a restart
- The proofs set a unit up, sign in and out, run both levels, and walk every module the face loads; packing found a face with a module missing whole

## [0.3.12] - 2026-11-19

- Pairing is the one way in. A caller who presented no bearer was answered by evo with capabilities of evo's choosing: a good part of the steward could be read, and a bearer with any capability was made for the asking, from the same machine, the same network and beyond it alike. Every earlier version that serves HTTPS is open so, and a unit of one should be taken off any network it does not trust until it is replaced. The usher's steward now puts a gate before evo's routes: a request with no valid bearer is refused with 401, unless it asks for a file of the face, for pairing, or for which shell is active. A test asks every operation evo lists, by every method, with no bearer, with nonsense for one and with a forged one, and `scripts/prove-unit.sh` asks an installed unit to make a bearer for nobody
- How many vouchers are held is told to a paired browser only, as everything else is
- A browser that is not paired is asked for the pairing code at once and is shown nothing of the steward's until it has it. Left without pairing, the page says so and offers to pair; it does not say the steward is down. The line over which the face hears what happens is opened once the browser is paired
- `docs/deploying.md` says how a unit is run in Docker, behind a proxy and on a Synology, which certificates it can be given, and the least to set. Every command in it is marked as proven, run, or taken from the maker's documentation
- `packaging/docker/compose.yaml` runs the unit in a container as its own account, with no capability, no privilege to gain and a root file system it cannot write to, its pairing code given as a secret
- An example for each of nginx, Apache httpd, Caddy and Traefik under `packaging/proxy/`: the proxy holds the site's certificate, speaks HTTPS to the unit, believes it by the unit's own authority, and passes the WebSocket on
- `scripts/prove-proxy.sh` proves the Compose file and the four examples as they stand, and CI runs it on every push
- `scripts/wiki-pictures.sh` makes the pictures of the face the manual shows, from the face itself
- The refusal of a voucher that is held or was handed out already is written without the run of blanks it had
- The guide says that the image is published by a release of the repository, and how one is made from a checkout

## [0.3.11] - 2026-11-19

- The administrator says in which order the voucher types stand at the counter: "Up" and "Down" move a type in the list on the Voucher types page, and the counter follows at once. `issue.counter` takes `order_types`, which names every type once; `types` and `offered` return the types in that order, and a type defined later stands last. The order is kept through a restart
- Whoever moves a type by the keyboard stays at its button, and at the button for the other way where the type has reached an end of the list

## [0.3.10] - 2026-11-19

- The voucher types are the administrator's to define, on the Voucher types page. A unit comes with none. The configuration file of predefined types that 0.3.9 read, and the three types its package brought, are gone: a file left under `/etc/evo/plugins.d/` is read no more
- The days and the number of devices of a type are fixed, or are chosen for each voucher by whoever issues it, up to what the type allows. A type says so with `up_to_days` and `up_to_guests`; `hand` takes the `days` and the `guests` chosen and answers the terms the voucher was issued on. No voucher is held for a type with a choice
- Each type is enabled for the front desk or not. `issue.counter` takes `enable_type`, and `offered`, which tells the types a front desk is offered: the enabled ones. `types` tells every type, with the names of the disabled
- One type is the default, the one a point of issue with a single button issues: a type with nothing to choose, that is enabled. `issue.counter` takes `set_default`; `types` and `offered` name the default. The first type that can be the default is, until the administrator says another; the default is not deleted, disabled or given a choice while another type could be the default
- The voucher types an earlier version kept are read as they are: every one enabled, the first that can be the default made it
- On the Voucher types page "Add a voucher type" opens a form for the name, how long a voucher lasts, the devices and the limits; a type is edited and deleted from the list, enabled or disabled by a switch, and made the default. A name that is taken is not added over. Where the default cannot be disabled, deleted or given a choice, the page says why
- The counter offers the enabled types and no others, and marks the default. A type with days or devices to choose asks for them first, says how far each goes, and refuses a number beyond it before the controller is asked. A voucher shown says what it was issued for
- What a voucher gives is said in devices, where it was said in guests
- The list of voucher types is worked with the keyboard as with a pointer, and whoever works it is still at the same control when it has been drawn again
- Every program comes as an RPM beside its Debian package, for `x86_64` and `aarch64`: `scripts/package.sh` makes both from one tree in one run, the RPM with rpmbuild, the same package for the same tree. The steward's RPM is the unit its Debian package is: the same files in the same places, the configuration kept when a newer package comes, the account made, the service started on a first installation, started again by a newer package where it runs, stopped when the package goes
- An RPM is removed and never purged: what the steward kept, the account and the configuration that was changed stay
- `scripts/prove-unit.sh` takes the RPM as it takes the Debian package, and installs and removes it with dnf. CI proves it on both architectures in a container of AlmaLinux 9 that systemd runs, with `scripts/prove-unit-rpm.sh`; a release carries the RPMs, in `SHA256SUMS` with the rest
- Packing needs rpmbuild, the package `rpm` on Debian and Ubuntu

## [0.3.9] - 2026-11-18

- A unit's administrator predefines voucher types. The counter reads them from its configuration, `org.evoframework.usher.counter.toml` in the steward's directory of plugin configurations, one `[[types]]` table for each. They are on offer from the first start, before the unit's own and in the order they are written in, and are changed in that file alone: `types` tells their names as `predefined`, `put_type` and `drop_type` refuse them, and the screen shows them as predefined, with nothing to drop them by. A steward does not start on a file it cannot go by, and says what is wrong with it
- The steward's package, the archive and the image bring the file with three types, an hour, a day and a week for one guest, at `/etc/evo/plugins.d/`; it is kept when a newer package comes. `scripts/prove-unit.sh` proves that a unit offers them, and one more written into the file since
- The face has a bar with the usher's mark and name, and a menu. What is stocked stands on pages, one shown at a time: Counter, Vouchers, Voucher types, Network and Controller. The counter is the page a browser opens on
- A page has an address of its own, `#/` and its name, so that back, forward and a reload keep to it; an address that names no page shows the first
- Which UI shelves, and of a shelf which widget kinds, stand on which page is said in the shell's `pages.json`, which takes the place of `order.json`. What is stocked and named by no page stands on a last page, More; a page with nothing stocked is not offered
- What stands on a page that is not shown stays as it was left, and still hears what the others do: a voucher handed out at the counter is in the list of the controller's vouchers when that page is opened
- The menu is used with the keyboard as with a pointer, marks the page that is shown, and folds into a button on a narrow screen
- The pairing screen wears the mark and the name too. They are drawn in one place, `brand.js`
- Where the steward says again what it said before, the screen is left untouched, and what is being typed keeps its place
- No caller locks a paired browser out of the counter. evo lets anyone who stands before a home player raise its household's level of protection, with nothing presented, and takes the device's password to lower it; on an usher that kept every paired browser from every shelf, and a unit run as a service has no password to lower it with. The usher's steward names no settings group for a household, so no level protects anything here
- The usher is built on evo 0.1.13.2, which tells a plugin by name why the steward refused what it asked of another shelf. The counter passes such a refusal on under its name, as one of permission, where it said only that the shelf was not reached; and where the reserve is refused it so, it hands out nothing, and has no voucher minted in the place of one it may not take
- The refusal of a voucher whose type is kept on other terms is written without the run of blanks it had

## [0.3.8] - 2026-11-18

- The steward is installed and started as a service. `evo-usher-steward_<version>_<arch>.deb` makes a machine a unit: the program, the usher's face and its catalogue under `/opt/evo`, the configuration as `/etc/evo/evo.toml`, and `evo.service`, which runs the steward as an account of its own, `evo`, from when the machine starts. The paths are evo's defaults and the service is evo's reference unit, with the usher's choices: the face on port 8443 of every address, and a steward without privilege, capability or device, its system calls filtered
- `scripts/prove-unit.sh` proves the package on a machine made for it: installed, started by systemd, the face asked as a browser asks it, a browser paired, the service started again, the package removed and purged. CI runs it on every push, for both architectures
- A unit that was given no pairing code makes one. Where the file `EVO_PAIR_PRESEED_FILE` names is not there, the steward writes a code of its own to it, for its owner alone to read. The service names the file in `/run/evo`, which is new at every start: so is the code, and one that was used or seen pairs nothing after the next start
- The archive carries the steward and what stands beside it on a unit: the UI root, the catalogue, the configuration, the service and the account
- The image is the steward: the unit as the package installs it, on an empty image, run as the account 10001, with what it keeps in a volume at `/var/lib/evo`. It was the core, which does nothing yet. `scripts/image.sh --here` keeps the image for this machine, and `scripts/try-image.sh` runs it
- `evo-usher-steward --version` names the build of the usher, as every program of the usher does; it named the evo it stands on
- The steward contains the evo framework, whose steward and runtime are under the Business Source License 1.1. evo's licence goes wherever the steward goes, as `LICENSE-evo.txt`: in the archive, in the steward's package and in the image, which says so in its label. A test holds the text to the evo the usher is built on
- The programs are built with the C compiler for musl, the package `musl-tools`: what the steward stands on is partly written in C

## [0.3.7] - 2026-11-18

- A voucher handed out for a wireless network that is joined without a passphrase comes with the symbol a phone joins that network from. `hand` answers `join`: the join text, and the QR symbol that carries it, made by the crate that draws the voucher label. The counter draws the symbol beside the code
- "Show to the guest" puts the voucher before the guest, alone on the screen: the network, the symbol, the code and what the voucher gives, as large as the screen gives
- `networks.directory` keeps how the chosen network is joined with the choice, and tells it. A network chosen before this version is chosen again for the symbol
- A hotspot of which the controller does not say the kind is shown as a hotspot

## [0.3.6] - 2026-11-18

- The face has a look of its own, and wears it as a theme. `org.evoframework.usher.theme.frost` is an evo `theme` in the UI root: the colours, the corners and the type of the face as tokens, dark unless the browser asks for light, and the stylesheet that sets them as custom properties under the names the evo family's shells bind
- The usher's shell is drawn in the theme the steward says is active, and in Frost while none is; when another is made active, every open screen is drawn in it at once. The shell says in its manifest that it supports themes
- The look: a backdrop with a glow in it, panes of glass over it, shelves named in small capitals, voucher types as tiles, how a voucher stands as a word with a light before it, the chosen network lit, the voucher handed out set apart by a bar of the theme's colour. What is pointed at or pressed fades into its state, and does not for a reader who asks for stillness; the widget kinds say so
- Frost says it is AAA. A test holds every colour it writes in at 7 to 1 or more against every surface it is written on, and another holds its stylesheet to its manifest
- The custom properties the widgets read are the evo family's: `--evo-text`, `--evo-text-muted`, `--evo-input-bg`, `--evo-border`, `--evo-hover`, with `--primary`, `--destructive`, `--status-ok`, `--status-warn` and `--radius`
- With `USHER_SCHEME` set to `dark` or `light`, the tests of the face ask for that page, for the picture they write

## [0.3.5] - 2026-11-18

- The counter writes every voucher it hands out down: which, of which type, when, and whether it was held or minted for the asking. `issue.counter` takes `handed`, which tells the hand-outs of the vouchers asked about, or the newest hundred; `hand` says when; `assign` refuses a voucher that was handed out here. The record is kept through a restart
- The list of the controller's vouchers shows a voucher handed out as handed out, with the moment, until its guest uses it, and does not offer it for handing out
- The list shows the answer to what was asked for last, where it is asked for from several places at once

## [0.3.4] - 2026-11-18

- A caller on the same network who presents nothing is refused what lets guests on, as a caller from beyond the network is. The steward withholds the privilege evo otherwise gives a caller on the LAN; pairing is still open to one, and a paired browser is answered. How many vouchers are held is still told to anyone
- The usher is built on evo 0.1.13.1, the release that lets a distribution withhold that privilege
- The pairing code is shown as it is typed, so that it can be looked over before it is sent, and the spaces around it are dropped. The field is a one-time code to the browser, which has no reason to fill it from what it keeps. A code that is empty is not sent, and no second is sent while the first is unanswered. try.sh says where the code is kept
- A guest is handed a voucher from the screen. A new plugin, `org.evoframework.usher.counter`, stocks the shelf `issue.counter`: it keeps the voucher types on offer, each the terms a voucher is minted on under a name, and hands out a voucher of one of them, minted on the controller for the asking, for the wireless network vouchers are for. It asks the steward's other shelves as any caller does, and passes their refusals on in their own words. The shape of the shelf is `schemas/org.evoframework.usher/issue/counter.v1.toml`
- Two widgets for it, on the UI shelf `issue.counter`: `usher.counter`, with one button for each voucher type, which shows the voucher handed out large, with the network it is for and what it gives; and `usher.types`, with which a type is kept and dropped. The list of the controller's vouchers is asked for again when a voucher is handed out
- A voucher the controller has already, and no guest has used, is assigned for handing out from the list of the controller's vouchers. `issue.counter` takes `assign`: the voucher is held for the type its note names, and brings that type, on its own terms, where none of that name is kept. A voucher assigned takes precedence: `hand` gives out one held for the type before it has one minted, also while the controller is away, and says which of the two it was
- `stock.reserve` takes `held`, which tells the vouchers it holds, and `release`, which gives one up without handing it out. One assigned is taken back from the list, is given up when it is revoked there, and the list says which assigned vouchers are no longer good on the controller
- The counter's buttons say how many vouchers are held for a type
- `networks.directory` takes `chosen`, which tells the wireless network vouchers are for as it is kept, and asks the controller nothing
- The usher's shell puts the UI shelves its `order.json` names first on the screen; the counter stands first

## [0.3.3] - 2026-11-17

- The usher has a face, in a browser. The steward serves it over its HTTPS listener from one directory, the UI root, `ui/` in this repository: the door, which opens the shell the steward says is active and the usher's own while none is; the usher's shell, an evo `ui_shell`, which draws what the steward says is stocked on each UI shelf; and the usher's widgets, an evo `widget_kind_pack`
- `usher.controller` looks at a controller and sets it, in the two steps the shelf has: the address, with the certificate that stands there shown for comparing, then the key. `usher.reserve` counts the vouchers kept on the unit, by type
- `usher.vouchers` lists the vouchers the controller has for a site, the valid and the expired apart, each with its code, whether it has been used, when it was minted, how long it lasts, its limits and its note, and revokes one once the operator has said so twice. `usher.reserve` is headed as what it is, the vouchers minted ahead and kept on the unit, so that it is not read as the controller's
- The controller plugin stocks a second shelf, `networks.directory`, from its one line to the controller. `networks` lists the wireless networks of a site, each with what the controller says of it: the network and VLAN it puts a guest on, how it is joined, whether it asks for a voucher. `choose` makes one of them the network vouchers are for, the one a voucher names to its guest, and the choice is kept. It is the usher's own: the controller lets a voucher in on every wireless network of its site that asks for one, and holds it to none. `usher.networks` lists them, takes the choice, and says so
- The shape of `networks.directory` is written down as a schema, and the plugin is held to it as to the other
- An answer of the controller is read for what is needed: of a voucher, its identifier and its code, the code as a text or as a number; of a wireless network, its identifier and its name. The rest is told where the controller tells it. Where an answer is not what Ubiquiti's description says, the refusal says where it differs and which names stand there, never what stands under them, and the steward's log says the same
- `evo-usher-steward` declares a UI shelf for `access.controller`, for `networks.directory` and for `stock.reserve`, each with the widget it is drawn with; the plugin that stocks the catalogue shelf is on the screen and declares nothing for it. It admits the shells and widget packs under its search roots before its plugins. Started without a UI root it has no face and hands out vouchers all the same
- Another shell placed in the UI root and made active with the steward's `activate_ui_shell` takes the place of the usher's on every open screen, with nothing else changed
- Every request that sets, reads or spends what lets guests on to the network asks for evo's `network_admin` capability; only `count` on `stock.reserve` is answered to anyone. A browser pairs on the code the unit is given before it is first started, and keeps the bearer the steward answers with
- `info` on `access.controller` no longer refuses when the controller that is set does not answer: it says that it is set, and why it does not answer
- The face is held to the steward as it runs, in Chrome or Chromium without a window: a browser pairs, then sets a simulated controller from the screen and chooses the network its vouchers are for
- The controller plugin has been set on a UniFi Network application, version 11.0.99, and has read its version and its sites
- `scripts/try.sh` runs the steward with its face on a directory of its own, on the loopback address, for looking at it
- The UI root is not yet in the archive, the packages or the image

## [0.3.2] - 2026-11-17

- The shapes of the two stocked shelves, `access.controller` and `stock.reserve`, are written down as schemas in the format of evo-catalogue-schemas, under `schemas/org.evoframework.usher/`: the requests each shelf takes, their payloads, and what a plugin on the shape must hold to
- A test in each plugin holds it to its shelf's schema: it takes exactly the requests the schema declares, on that shelf and at that shape

## [0.3.1] - 2026-11-17

- The controller plugin, `org.evoframework.usher.controller.unifi`, on the shelf `access.controller`: it sets the UniFi Network controller to mint on, says the controller's version and its sites, mints vouchers on terms, lists them and revokes them. It is written from Ubiquiti's published description of the UniFi Network API, version 11.0.97
- A controller is spoken to over HTTPS only, and is believed on a certificate the public authorities vouch for or on one certificate held to its fingerprint; `probe` says what a controller presents and sends it nothing. A controller is set only once it has answered, and one that is not believed is sent nothing
- The key is kept in a file only its owner may read, apart from the rest of what the plugin keeps
- The plugin is held to a simulated controller written from the same description. It has not yet been run against a controller
- `evo-usher-steward` admits the controller plugin beside the stock; its tests take a voucher from the controller into the stock and out to a guest, through the steward, and across a restart

## [0.3.0] - 2026-11-17

- unifi-evo-usher is a distribution of the [evo framework](https://github.com/foonerd/evo-core): a catalogue and a set of plugins on the evo steward, pinned to evo-core 0.1.13
- The catalogue, `catalogue/usher.toml`: the racks access, networks, stock, issue and printing, each with its shelf; the subjects controller, guest network, voucher type, voucher, point of issue, printer, place and person; and the relations between them
- `evo-usher-steward`: the evo steward composed with the usher's plugins. It reads the catalogue, admits the plugins and answers on the steward's client socket
- The stock plugin, `org.evoframework.usher.stock`, on the shelf `stock.reserve`: it takes vouchers in by type, hands each out once, oldest first, and says how many it holds. What it holds is kept through a restart, and a voucher once handed out is not taken in again
- `evo-usher-steward` is built and tested and is not yet in the archive, the packages or the image

## [0.2.0] - 2026-11-16

- The voucher label: drawn once, in software, in the dots of the printer it is for. It carries the code a phone joins the guest network from, the voucher code, what the voucher gives and what to do with it; it is laid across wide tape and along narrow tape, fills a label of a fixed length whichever way it lies, and paper too small for it is refused with both sizes. The typeface is Inter
- The Brother QL label printers in their raster language, written from Brother's published command references: the QL-500, 550, 560, 570, 580N, 650TD, 700, 1050 and 1060N; the QL-600, 710W and 720NW; the QL-800, 810W, 820NWB and 820NWBc; the QL-1100, 1110NWB and 1115NWB. Each model is sent the commands its own reference lists. Continuous tape and labels of a fixed length, on the 720-pin and the 1296-pin head; red and black tape on the models that print it
- Every model is listed with the evidence that the station prints on it: proven, to reference or to specification. For the QL-800, 810W and 820NWB the station sends, byte for byte, what a program confirmed on those printers sends; the others are held to their references. None is proven yet
- A printer is reached over its USB printer device or a TCP port. Over USB it names itself and its media, is not sent a label while it reports trouble, and a label counts as printed when the printer says so. Over TCP a printer that answers is treated the same; one that does not is named and sent the label on trust
- `evo-usher-station printer models` lists the models; `printer status` asks a printer how it is and says what it answers, down to the bytes; `printer test` prints a specimen voucher label on what the printer has loaded
- The archive and the station's package carry the licence of the typeface, `OFL-Inter.txt`

## [0.1.0] - 2026-11-16

- The workspace and its two programs, `evo-usher-core` and `evo-usher-station`: each answers `--version` with its name, its version, the commit it was built from and the target it was built for, and refuses everything else with the usage and a non-zero exit. Nothing is issued, shown or printed yet
- Built static for amd64 and arm64, each on a machine of its own architecture, proven static and run where it was built
- Packed per architecture as an archive of both programs and as a Debian package per program, installed under `/opt/evo/bin`; the core as an image for both architectures, the static program on an empty image
- A release is signed with the evo release key: `MANIFEST` and its signature in every archive, `SHA256SUMS` and its signature beside the assets
