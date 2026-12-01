#!/bin/bash
# Proof that the installer makes a machine a satellite, and brings one
# to a newer version: on this machine, with its own system manager. A
# unit is installed from the steward's package and started as a demo;
# the installer is given a release made here, signed with a key made
# here, and is refused where the release is not signed with the key it
# is told; it installs the station's package, tells the machine its
# unit, and starts the satellite as a service, which runs as an account
# that is not root's, listens on this machine alone, is adopted by the
# code in its log and hands out a voucher; run again with nothing said,
# the installer keeps what the machine was told, a line of the
# operator's own among it, and the satellite is the one that was
# adopted; and the package is purged.
#
#   sudo scripts/prove-satellite-machine.sh <directory of packages>
#
# The directory is what scripts/package.sh makes, dist: the steward's
# and the station's Debian package for this machine, and the installer.
#
# The screen is not started here: it needs a console and a panel. What
# is proven of it is that the package brings its service and its
# account.
#
# It is for a machine that is made for the proof and thrown away after
# it: one of CI's, or a virtual one. It installs two services, so it
# refuses a machine that has either package already, and it leaves the
# machine without them.
set -euo pipefail

dist=${1:?the directory of packages, as scripts/package.sh makes it}
[[ $EUID -eq 0 ]] || { echo "prove-satellite-machine: run as root" >&2; exit 1; }
[[ -d /run/systemd/system ]] || { echo "prove-satellite-machine: no system manager runs this machine" >&2; exit 1; }
for tool in apt-get dpkg-deb curl jq base64 openssl ss; do
  command -v "$tool" > /dev/null || { echo "prove-satellite-machine: $tool is not on this machine" >&2; exit 1; }
done
arch=$(dpkg --print-architecture)
dist=$(readlink -f "$dist")
steward=$(find "$dist" -maxdepth 1 -name "evo-usher-steward_*_$arch.deb" | head -1)
station=$(find "$dist" -maxdepth 1 -name "evo-usher-station_*_$arch.deb" | head -1)
script="$dist/evo-usher-satellite.sh"
[[ -n "$steward" && -n "$station" && -r "$script" ]] || { echo "prove-satellite-machine: $dist has not the steward's and the station's package for $arch, and the installer" >&2; exit 1; }
version=$(dpkg-deb -f "$station" Version)
for package in evo-usher-steward evo-usher-station; do
  ! dpkg-query -W -f='${Status}' "$package" 2> /dev/null | grep -q 'ok installed' \
    || { echo "prove-satellite-machine: $package is on this machine already; this is for a machine made for the proof" >&2; exit 1; }
done

FACE=https://127.0.0.1:8443
AUTHORITY=/var/lib/evo/state/https/ca.crt
AT=http://127.0.0.1:8480
SETTINGS=/etc/evo-usher/station.env
DEMO=/etc/systemd/system/evo.service.d/demo.conf
# Who the proof sets the unit up as. Made up.
NAME="Anna"
PASSWORD="three small owls sing"
work=$(mktemp -d)

tidy() {
  DEBIAN_FRONTEND=noninteractive apt-get purge -y evo-usher-station evo-usher-steward > /dev/null 2>&1 || true
  rm -f "$DEMO"
  rmdir "$(dirname "$DEMO")" 2> /dev/null || true
  systemctl daemon-reload || true
  rm -rf "$work"
}
trap tidy EXIT

fail() {
  echo "prove-satellite-machine: $*" >&2
  echo "prove-satellite-machine: what the satellite said:" >&2
  journalctl -u evo-usher-satellite.service --no-pager -n 40 >&2 || true
  exit 1
}

# The unit, asked as a browser asks it; and the satellite, asked as its
# own screen asks it. The status goes to standard output, the answer
# into $work/answer.
unit() {
  local route="$1" payload="${2:-}" bearer="${3:-}"
  local -a with=(--silent --show-error --cacert "$AUTHORITY" --max-time 40 --output "$work/answer" --write-out '%{http_code}')
  [ -z "$bearer" ] || with+=(--header "Authorization: Bearer $bearer")
  [ -z "$payload" ] || with+=(--header "Content-Type: application/json" --data "$payload")
  curl "${with[@]}" "$FACE/usher/v1/$route" 2> "$work/curl.err" || true
}
screen() {
  local path="$1" payload="${2:-}"
  local -a with=(--silent --show-error --max-time 40 --output "$work/answer" --write-out '%{http_code}')
  [ -z "$payload" ] || with+=(--header "Content-Type: application/json" --header "Authorization: Bearer station" --data "$payload")
  curl "${with[@]}" "$AT$path" 2> "$work/curl.err" || true
}
request() {
  jq -cn --arg shelf "$1" --arg type "$2" --arg payload "$(printf '%s' "$3" | base64 -w0)" \
    '{shelf: $shelf, request_type: $type, payload_b64: $payload}'
}
# Wait until the satellite's service runs and its page answers.
up() {
  local tries=0
  until systemctl is-active --quiet evo-usher-satellite.service && [ "$(screen /satellite/)" = 200 ]; do
    tries=$((tries + 1))
    [ "$tries" -lt 120 ] || fail "the satellite's service does not come up: $(systemctl is-active evo-usher-satellite.service || true) $(cat "$work/curl.err")"
    sleep 0.5
  done
}
# The satellite is the one adopted, and hands out a voucher.
hands_out() {
  [ "$(screen /usher/v1/satellite_sign_in '{"secret":"station"}')" = 200 ] \
    && jq -e '.adopted == true and .token == "station" and .name == "Hall"' "$work/answer" > /dev/null \
    || fail "the satellite is not the one adopted $1: $(cat "$work/answer")"
  [ "$(screen /api/v1/request "$(request issue.counter hand_default '{}')")" = 200 ] \
    && jq -r '.payload_b64' "$work/answer" | base64 -d | jq -e '.voucher.code | test("^[0-9]{10}$")' > /dev/null \
    || fail "the satellite hands out no voucher $1: $(cat "$work/answer")"
}

echo "prove-satellite-machine: the unit, from the steward's package, as a demo"
mkdir -p "$(dirname "$DEMO")"
printf '[Service]\nEnvironment=USHER_DEMO=1\n' > "$DEMO"
DEBIAN_FRONTEND=noninteractive apt-get install -y "$steward" > "$work/steward.log" 2>&1 || { cat "$work/steward.log" >&2; fail "the steward's package is not installed"; }
tries=0
until [ -s "$AUTHORITY" ] && [ "$(unit state)" = 200 ]; do
  tries=$((tries + 1))
  [ "$tries" -lt 120 ] || { journalctl -u evo.service --no-pager -n 40 >&2 || true; fail "the unit does not answer: $(cat "$work/curl.err")"; }
  sleep 0.5
done
jq -e '.demo == true' "$work/answer" > /dev/null || fail "the unit is no demo: $(cat "$work/answer")"
[ "$(unit set_up "$(jq -cn --arg name "$NAME" --arg password "$PASSWORD" '{name: $name, password: $password}')")" = 200 ] || fail "the unit is not set up: $(cat "$work/answer")"
bearer=$(jq -r '.token' "$work/answer")
echo "  ok    a unit runs on this machine as a demo, and is set up"

echo "prove-satellite-machine: a release of the proof's own"
release="$work/release"
mkdir -p "$release"
cp "$station" "$script" "$release/"
openssl genpkey -algorithm ed25519 -out "$work/proof.key" 2> /dev/null
openssl pkey -in "$work/proof.key" -pubout -out "$release/proof.pub"
(cd "$release" && sha256sum "$(basename "$station")" evo-usher-satellite.sh > SHA256SUMS)
openssl pkeyutl -sign -inkey "$work/proof.key" -rawin -in "$release/SHA256SUMS" -out "$release/SHA256SUMS.sig"
installer() { bash "$release/evo-usher-satellite.sh" --from "$release" --no-screen "$@" > "$work/installer.log" 2>&1; }

# The sums are signed with the proof's key, and not with the release's.
! installer --unit "$FACE" --unit-authority "$AUTHORITY" || fail "the installer takes a release that is not signed with the release's key: $(cat "$work/installer.log")"
grep -q "not signed with the release's key" "$work/installer.log" || fail "the installer refused, and said: $(cat "$work/installer.log")"
! dpkg-query -W -f='${Status}' evo-usher-station 2> /dev/null | grep -q 'ok installed' || fail "a release that was refused is installed"
# A package that is not the one the sums name.
cp -r "$release" "$work/tampered"
printf 'x' >> "$work/tampered/$(basename "$station")"
! bash "$work/tampered/evo-usher-satellite.sh" --from "$work/tampered" --key "$release/proof.pub" --no-screen > "$work/installer.log" 2>&1 \
  || fail "the installer takes a package the sums do not name"
grep -q "not the file the release's sums name" "$work/installer.log" || fail "the installer refused, and said: $(cat "$work/installer.log")"
echo "  ok    a release that is not signed with the key the installer is told, and a package its sums do not name, are refused, and nothing is installed"

echo "prove-satellite-machine: the machine is made a satellite"
installer --key "$release/proof.pub" --unit "$FACE/" --unit-authority "$AUTHORITY" --turn 90 || fail "the installer did not succeed: $(cat "$work/installer.log")"
grep -q "evo-usher-station $version is installed" "$work/installer.log" || fail "the installer said: $(cat "$work/installer.log")"
[ "$(/opt/evo/bin/evo-usher-station --version | cut -d' ' -f2)" = "$version" ] || fail "the station is $(/opt/evo/bin/evo-usher-station --version)"
grep -q "^STATION_UNIT=$FACE\$" "$SETTINGS" && grep -q '^STATION_UNIT_AUTHORITY=/etc/evo-usher/unit-ca.crt$' "$SETTINGS" \
  && grep -q '^STATION_SCREEN_TURN=90$' "$SETTINGS" || fail "the machine is told: $(grep -v '^#' "$SETTINGS")"
cmp -s "$AUTHORITY" /etc/evo-usher/unit-ca.crt || fail "the unit's authority is not kept on the machine"
[ "$(systemctl is-enabled evo-usher-satellite.service)" = enabled ] || fail "the satellite is not set to start with the machine"
up
pid=$(systemctl show -p MainPID --value evo-usher-satellite.service)
[ "$(ps -o user= -p "$pid" | tr -d ' ')" != root ] || fail "the satellite runs as root"
ss -ltnH 'sport = :8480' | grep -q '127\.0\.0\.1:8480' || fail "the satellite does not listen on this machine alone: $(ss -ltnH 'sport = :8480')"
! ss -ltnH 'sport = :8480' | grep -v -q '127\.0\.0\.1:8480' || fail "the satellite listens beyond this machine: $(ss -ltnH 'sport = :8480')"
[ "$(systemctl is-enabled evo-usher-screen.service 2> /dev/null || true)" != enabled ] || fail "a screen is set to start where none was asked for"
systemctl cat evo-usher-screen.service > /dev/null 2>&1 || fail "the package brings no service for the screen"
getent passwd evo-screen > /dev/null || fail "the package makes no account for the screen"
echo "  ok    the station's package is installed, the machine is told its unit, and the satellite runs as a service of its own account, on this machine alone"

tries=0
until journalctl -u evo-usher-satellite.service -o cat --no-pager | grep -E -o 'with the code [0-9]{6}' > "$work/code"; do
  tries=$((tries + 1))
  [ "$tries" -lt 60 ] || fail "the satellite does not show a code to be adopted by"
  sleep 0.5
done
code=$(tail -n 1 "$work/code" | grep -E -o '[0-9]{6}')
grep -q satellite.js "$work/answer" || { [ "$(screen /satellite/)" = 200 ] && grep -q satellite.js "$work/answer"; } || fail "the satellite's page is not the satellite's"
[ "$(unit adopt_satellite "$(jq -cn --arg code "$code" '{code: $code, name: "Hall"}')" "$bearer")" = 200 ] || fail "the satellite is not adopted by its code: $(cat "$work/answer")"
hands_out "after it was adopted"
echo "  ok    the satellite is adopted by the code in its log, serves its page to the machine's own screen and hands out a voucher"

echo "prove-satellite-machine: the installer again, with nothing said"
echo "STATION_NAMES=hall.example" >> "$SETTINGS"
kept=$(grep -v '^#' "$SETTINGS")
installer --key "$release/proof.pub" || fail "the installer did not succeed the second time: $(cat "$work/installer.log")"
grep -q "evo-usher-station $version is installed, as it was" "$work/installer.log" || fail "the installer said the second time: $(cat "$work/installer.log")"
[ "$(grep -v '^#' "$SETTINGS")" = "$kept" ] || fail "what the machine was told is not kept: $(grep -v '^#' "$SETTINGS")"
[ "$(systemctl show -p MainPID --value evo-usher-satellite.service)" != "$pid" ] || fail "the satellite was not started again"
up
hands_out "after the installer ran again"
echo "  ok    run again, the installer keeps what the machine was told, a line of the operator's own among it, starts the satellite again, and it is the satellite that was adopted"

echo "prove-satellite-machine: the package is purged"
DEBIAN_FRONTEND=noninteractive apt-get purge -y evo-usher-station > "$work/purge.log" 2>&1 || { cat "$work/purge.log" >&2; fail "the station's package is not purged"; }
! systemctl is-active --quiet evo-usher-satellite.service || fail "the satellite runs after its package was purged"
[ ! -e /etc/evo-usher ] && [ ! -e /opt/evo/bin/evo-usher-station ] || fail "the purged package left: $(ls /etc/evo-usher /opt/evo/bin 2> /dev/null)"
echo "  ok    purged, the satellite is stopped and what it was told is gone"

echo "[OK] prove-satellite-machine: $version on $arch"
