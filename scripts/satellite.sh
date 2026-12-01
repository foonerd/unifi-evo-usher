#!/bin/bash
# Makes a machine a satellite of unifi-evo-usher, and brings one that is
# a satellite to a newer version: the installer, and the upgrader.
#
# A release carries this file as evo-usher-satellite.sh:
#
#   curl -fLO https://github.com/foonerd/unifi-evo-usher/releases/latest/download/evo-usher-satellite.sh
#   sudo bash evo-usher-satellite.sh --unit https://192.0.2.10:8443 --unit-authority unit-ca.crt --turn 90
#
# and, run again with nothing said, brings the machine to the latest
# release with what it was told kept:
#
#   sudo bash evo-usher-satellite.sh
#
# What it does, each time: it fetches the station's package of a release
# for this machine, with the release's sums and their signature; checks
# the signature with the key below, and the package against the sums;
# installs what a satellite's screen needs beside the package (the
# compositor cage, Chromium, wlr-randr and a typeface); installs the
# package; writes what it was told into /etc/evo-usher/station.env,
# leaving every other line of the file as it is; and starts the
# satellite and its screen, or starts them again.
#
# What a machine is told:
#
#   --unit ADDRESS           the unit, by its HTTPS address, as
#                            https://192.0.2.10:8443: the machine runs
#                            the satellite as a service, and its screen
#                            opens that
#   --unit-authority FILE    the unit's own authority, taken from the
#                            unit once (its ca.crt); it is kept as
#                            /etc/evo-usher/unit-ca.crt
#   --page ADDRESS           instead of --unit: the unit's own page, as
#                            https://usher.example/satellite/, where the
#                            unit is reached under a name with a
#                            certificate a browser believes
#   --turn TURN              how the screen is turned: normal, 90, 180
#                            or 270; the touch panel turns with it
#   --touch-turn TURN        how the touch panel is turned, where it is
#                            not as the screen is
#   --output NAME            the screen that is turned, where the
#                            machine has more than one
#
# And of the installing itself:
#
#   --version VERSION        the release to install, as 0.3.32; the
#                            latest one otherwise
#   --no-screen              the satellite as a service alone: no
#                            compositor and no browser are installed,
#                            and no screen is started
#   --from DIRECTORY         the package, the sums and their signature
#                            from a directory on this machine, and
#                            nothing fetched
#   --key FILE               the public key the sums are checked with,
#                            for a release of one's own making
#
# It is for Debian and what is made from it, a Raspberry Pi's system
# among them (apt), and for Fedora and its kin (dnf), on amd64 and
# arm64. It is run as root.
set -euo pipefail

REPOSITORY=https://github.com/foonerd/unifi-evo-usher
SETTINGS=/etc/evo-usher/station.env
AUTHORITY=/etc/evo-usher/unit-ca.crt

# The public half of the key every release of unifi-evo-usher is signed
# with: keys/release-signing.pub of the repository.
release_key() {
  cat << 'KEY'
-----BEGIN PUBLIC KEY-----
MCowBQYDK2VwAyEA2vwkmT0GMbJFE1AxbrcpNZBimNHquk540/sWWY55FoM=
-----END PUBLIC KEY-----
KEY
}

say() { echo "satellite: $*"; }
fail() {
  echo "satellite: $*" >&2
  exit 1
}

unit="" authority="" page="" turn="" touch_turn="" output=""
version="" screen=yes from="" key=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --unit | --unit-authority | --page | --turn | --touch-turn | --output | --version | --from | --key)
      [[ $# -ge 2 ]] || fail "$1 is followed by what it names"
      case "$1" in
        --unit) unit=$2 ;;
        --unit-authority) authority=$2 ;;
        --page) page=$2 ;;
        --turn) turn=$2 ;;
        --touch-turn) touch_turn=$2 ;;
        --output) output=$2 ;;
        --version) version=${2#v} ;;
        --from) from=$2 ;;
        --key) key=$2 ;;
      esac
      shift 2
      ;;
    --no-screen)
      screen=no
      shift
      ;;
    *) fail "'$1' is not understood; the head of this file says what is" ;;
  esac
done

[[ $EUID -eq 0 ]] || fail "run as root: sudo bash $0"
[[ -z "$unit" || -z "$page" ]] || fail "--unit and --page are two ways; name one"
[[ -z "$unit" || "$unit" == https://* ]] || fail "--unit is the unit's HTTPS address, as https://192.0.2.10:8443"
[[ -z "$page" || "$page" == http://* || "$page" == https://* ]] || fail "--page is an address that begins with http:// or https://"
for said in "$turn" "$touch_turn"; do
  case "$said" in
    "" | normal | 90 | 180 | 270) ;;
    *) fail "a turn is normal, 90, 180 or 270, and not '$said'" ;;
  esac
done
[[ -z "$authority" || -r "$authority" ]] || fail "$authority, the unit's authority, is not a file that can be read"
[[ -z "$key" || -r "$key" ]] || fail "$key, the public key, is not a file that can be read"
[[ -z "$from" || -d "$from" ]] || fail "$from is no directory"
# Nothing of what a machine is told may break a line of its settings.
for said in "$unit" "$page" "$output"; do
  case "$said" in
    *[[:space:]]* | *\"* | *\'* | *\\* | *\$* | *\`*) fail "'$said' has a character in it that an address or a name has not" ;;
  esac
done

# The machine: how it installs, and which package is its own.
if command -v apt-get > /dev/null 2>&1; then
  manager=apt
  arch=$(dpkg --print-architecture)
elif command -v dnf > /dev/null 2>&1; then
  manager=dnf
  arch=$(uname -m)
else
  fail "this machine installs with neither apt nor dnf"
fi
case "$manager:$arch" in
  apt:amd64 | apt:arm64 | dnf:x86_64 | dnf:aarch64) ;;
  *) fail "unifi-evo-usher is built for amd64 and arm64, and this machine is $arch" ;;
esac
for tool in openssl sha256sum; do
  command -v "$tool" > /dev/null 2>&1 || fail "$tool is not on this machine"
done

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# One file of a release, whole or not at all.
fetch() {
  curl -fL --no-progress-meter --retry 5 --retry-delay 3 --retry-all-errors \
    --connect-timeout 20 --speed-limit 1024 --speed-time 30 -o "$2.part" "$1" \
    && mv "$2.part" "$2"
}

# The release: the one named, the one in the directory given, or the
# latest one.
if [[ -n "$from" ]]; then
  if [[ -z "$version" ]]; then
    case "$manager" in
      apt) found=$(find "$from" -maxdepth 1 -name "evo-usher-station_*_$arch.deb" | head -1) ;;
      dnf) found=$(find "$from" -maxdepth 1 -name "evo-usher-station-*-1.$arch.rpm" | head -1) ;;
    esac
    [[ -n "$found" ]] || fail "$from has no package of the station for this machine"
    found=$(basename "$found")
    case "$manager" in
      apt)
        version=${found#evo-usher-station_}
        version=${version%%_*}
        ;;
      dnf)
        version=${found#evo-usher-station-}
        version=${version%%-1.*}
        ;;
    esac
  fi
else
  command -v curl > /dev/null 2>&1 || fail "curl is not on this machine"
  if [[ -z "$version" ]]; then
    latest=$(curl -fsSLI --retry 3 --connect-timeout 20 -o /dev/null -w '%{url_effective}' "$REPOSITORY/releases/latest") \
      || fail "the latest release is not found at $REPOSITORY"
    version=${latest##*/v}
  fi
fi
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail "'$version' is no version, as 0.3.32 is"
case "$manager" in
  apt) package="evo-usher-station_${version}_${arch}.deb" ;;
  dnf) package="evo-usher-station-${version}-1.${arch}.rpm" ;;
esac

for file in "$package" SHA256SUMS SHA256SUMS.sig; do
  if [[ -n "$from" ]]; then
    [[ -r "$from/$file" ]] || fail "$from has no $file"
    cp "$from/$file" "$work/$file"
  else
    fetch "$REPOSITORY/releases/download/v$version/$file" "$work/$file" \
      || fail "$file of release $version is not fetched"
  fi
done

# The sums are the release's own, and the package is the one they name.
if [[ -n "$key" ]]; then
  cp "$key" "$work/key.pub"
else
  release_key > "$work/key.pub"
fi
openssl pkeyutl -verify -pubin -inkey "$work/key.pub" -rawin \
  -in "$work/SHA256SUMS" -sigfile "$work/SHA256SUMS.sig" > /dev/null 2>&1 \
  || fail "the sums of release $version are not signed with the release's key; nothing is installed"
want=$(awk -v file="$package" '$2 == file || $2 == "*" file { print $1 }' "$work/SHA256SUMS")
have=$(sha256sum "$work/$package" | cut -d' ' -f1)
[[ -n "$want" && "$want" == "$have" ]] \
  || fail "$package is not the file the release's sums name; nothing is installed"

# What stands on the machine now.
case "$manager" in
  apt) before=$(dpkg-query -W -f='${Version}' evo-usher-station 2> /dev/null || true) ;;
  dnf) before=$(rpm -q --qf '%{VERSION}' evo-usher-station 2> /dev/null || true) ;;
esac
[[ "$before" != *"not installed"* ]] || before=""

# What a satellite's screen needs beside the package.
if [[ "$screen" == yes ]]; then
  case "$manager" in
    apt)
      missing=()
      for needed in cage chromium wlr-randr fonts-liberation; do
        dpkg-query -W -f='${Status}' "$needed" 2> /dev/null | grep -q 'ok installed' || missing+=("$needed")
      done
      if ((${#missing[@]})); then
        say "installing ${missing[*]}"
        apt-get update -q > "$work/apt.log" 2>&1 || { cat "$work/apt.log" >&2; fail "apt-get update did not succeed"; }
        DEBIAN_FRONTEND=noninteractive apt-get install -y -q --no-install-recommends "${missing[@]}" > "$work/apt.log" 2>&1 \
          || { cat "$work/apt.log" >&2; fail "${missing[*]} are not installed"; }
      fi
      ;;
    dnf)
      dnf install -y -q cage chromium wlr-randr liberation-sans-fonts > "$work/dnf.log" 2>&1 \
        || { cat "$work/dnf.log" >&2; fail "cage, chromium, wlr-randr and a typeface are not installed"; }
      ;;
  esac
fi

# The package. What the machine was told before is kept.
case "$manager" in
  apt)
    DEBIAN_FRONTEND=noninteractive apt-get install -y -q --allow-downgrades \
      -o Dpkg::Options::=--force-confold "$work/$package" > "$work/install.log" 2>&1 \
      || { cat "$work/install.log" >&2; fail "$package is not installed"; }
    ;;
  dnf)
    dnf install -y -q "$work/$package" > "$work/install.log" 2>&1 \
      || { cat "$work/install.log" >&2; fail "$package is not installed"; }
    ;;
esac
[[ -r "$SETTINGS" ]] || fail "$SETTINGS is not there after the package was installed"

# Tell the machine one thing: the line of the settings that names it,
# said or not said until now, is that line from now on; where there is
# none, it is added at the end. Every other line stays as it is.
tell() {
  awk -v name="$1" -v value="$2" '
    BEGIN { told = 0 }
    !told && ($0 ~ "^#?" name "=") { print name "=" value; told = 1; next }
    { print }
    END { if (!told) print name "=" value }
  ' "$SETTINGS" > "$work/settings"
  cat "$work/settings" > "$SETTINGS"
}
# Take one thing back that the machine was told: its line says nothing.
untell() {
  awk -v name="$1" '
    ($0 ~ "^" name "=") { print "#" $0; next }
    { print }
  ' "$SETTINGS" > "$work/settings"
  cat "$work/settings" > "$SETTINGS"
}

if [[ -n "$authority" ]]; then
  install -D -m 644 "$authority" "$AUTHORITY"
fi
if [[ -n "$unit" ]]; then
  tell STATION_UNIT "${unit%/}"
  tell STATION_UNIT_AUTHORITY "$AUTHORITY"
  untell STATION_SCREEN_URL
fi
if [[ -n "$page" ]]; then
  tell STATION_SCREEN_URL "$page"
  untell STATION_UNIT
fi
[[ -z "$turn" ]] || tell STATION_SCREEN_TURN "$turn"
[[ -z "$touch_turn" ]] || tell STATION_SCREEN_TOUCH_TURN "$touch_turn"
[[ -z "$output" ]] || tell STATION_SCREEN_OUTPUT "$output"

# What the machine is, by what it is told now.
serves=no
if grep -q '^STATION_UNIT=.' "$SETTINGS"; then
  serves=yes
  [[ -r "$AUTHORITY" ]] || say "the unit's authority is not at $AUTHORITY yet: name it with --unit-authority, or the satellite believes no unit"
fi

# The services: the satellite where the machine runs one, and the
# screen. Each is started, or started again as what was installed.
if [[ -d /run/systemd/system ]]; then
  systemctl daemon-reload
  if [[ "$serves" == yes ]]; then
    systemctl enable --quiet evo-usher-satellite.service
    systemctl restart evo-usher-satellite.service
  else
    systemctl disable --quiet --now evo-usher-satellite.service 2> /dev/null || true
  fi
  if [[ "$screen" == yes ]]; then
    systemctl enable --quiet evo-usher-screen.service
    systemctl restart evo-usher-screen.service
  fi
else
  say "no system manager runs this machine: nothing is started here"
fi

if [[ -z "$before" ]]; then
  say "evo-usher-station $version is installed"
elif [[ "$before" == "$version" ]]; then
  say "evo-usher-station $version is installed, as it was"
else
  say "evo-usher-station is $version, and was $before"
fi
if [[ -d /run/systemd/system ]]; then
  [[ "$serves" != yes ]] || say "the satellite as a service: $(systemctl is-active evo-usher-satellite.service || true)"
  [[ "$screen" != yes ]] || say "the screen: $(systemctl is-active evo-usher-screen.service || true)"
fi
if [[ "$serves" == yes ]]; then
  say "a satellite that is not adopted yet shows its code on its screen, and in: journalctl -u evo-usher-satellite"
elif ! grep -q '^STATION_SCREEN_URL=.' "$SETTINGS"; then
  say "the machine is told no unit yet: run this again with --unit and --unit-authority, or with --page"
fi
