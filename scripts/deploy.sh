#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

TARGET=aarch64-unknown-linux-musl
BIN="target/$TARGET/release/extendosd"
REMOTE_DIR=/run/extendosd-dev
DROPIN_DIR=/run/systemd/system/extendosd.service.d

mode=deploy
follow=1

for arg in "$@"; do
    case "$arg" in
        --no-logs) follow=0 ;;
        --restore) mode=restore ;;
        --logs) mode=logs ;;
        *) echo "usage: $0 [--no-logs | --restore | --logs]" >&2; exit 2 ;;
    esac
done

if command -v ssh.exe >/dev/null 2>&1; then
    SSH=ssh.exe
    KNOWN_HOSTS=NUL
else
    SSH=ssh
    KNOWN_HOSTS=/dev/null
fi

SSH_OPTS=(-o BatchMode=yes -o StrictHostKeyChecking=no -o "UserKnownHostsFile=$KNOWN_HOSTS" -o LogLevel=ERROR -o ConnectTimeout=8)

find_car_thing() {
    if ! command -v powershell.exe >/dev/null 2>&1; then
        echo "set EXTENDOS_HOST, e.g. EXTENDOS_HOST=root@extendos.local" >&2
        exit 1
    fi

    local info
    info=$(cd /mnt/c && powershell.exe -NoProfile -Command \
        '$a = Get-NetAdapter | Where-Object { $_.InterfaceDescription -match "UsbNcm" -and $_.Status -eq "Up" } | Select-Object -First 1; if ($a) { "$($a.ifIndex) $($a.MacAddress)" }' \
        | tr -d '\r')

    if [ -z "$info" ]; then
        echo "car thing not found (no UsbNcm adapter up on windows)" >&2
        exit 1
    fi

    local idx=${info%% *}
    local m4 m5 m6
    IFS=- read -r _ _ _ m4 m5 m6 <<<"${info#* }"

    echo "root@fe80::11:55ff:fe${m4,,}:${m5,,}${m6,,}%${idx}"
}

HOST=${EXTENDOS_HOST:-$(find_car_thing)}

remote() {
    (cd /mnt/c 2>/dev/null || true; "$SSH" "${SSH_OPTS[@]}" "$HOST" "$@")
}

logs() {
    echo "==> logs (ctrl+c to stop)"
    remote -t 'journalctl -u extendosd -f -n 30 -o cat' || true
}

if [ "$mode" = logs ]; then
    logs
    exit 0
fi

if [ "$mode" = restore ]; then
    echo "==> restoring installed extendosd on $HOST"
    remote "rm -rf $DROPIN_DIR $REMOTE_DIR; systemctl daemon-reload; systemctl restart extendosd; systemctl is-active extendosd"
    exit 0
fi

echo "==> building"
cargo build --release --target "$TARGET"

echo "==> deploying to $HOST"
sum=$(sha256sum "$BIN" | cut -d' ' -f1)
env_line=${EXTENDOSD_ENV:+Environment=$EXTENDOSD_ENV}

remote "mkdir -p $REMOTE_DIR && cat > $REMOTE_DIR/extendosd.new && chmod +x $REMOTE_DIR/extendosd.new" < "$BIN"

remote "set -e
    [ \"\$(sha256sum $REMOTE_DIR/extendosd.new | cut -d' ' -f1)\" = $sum ] || { echo 'upload corrupted' >&2; exit 1; }
    mv $REMOTE_DIR/extendosd.new $REMOTE_DIR/extendosd
    pkill -f '^/tmp/extendosd' 2>/dev/null || true
    mkdir -p $DROPIN_DIR
    printf '[Service]\nExecStart=\nExecStart=$REMOTE_DIR/extendosd\n$env_line\n' > $DROPIN_DIR/10-dev.conf
    systemctl daemon-reload
    systemctl restart extendosd
    sleep 1
    systemctl is-active --quiet extendosd || { journalctl -u extendosd -n 20 -o cat --no-pager >&2; exit 1; }
"

echo "==> running ${sum:0:12}${EXTENDOSD_ENV:+ ($EXTENDOSD_ENV)}"

if [ "$follow" = 1 ]; then
    logs
fi
