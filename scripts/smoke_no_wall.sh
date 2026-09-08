#!/usr/bin/env bash
# Smoke test for the no-wall fork: verifies (a) the TUI launches straight away
# with zero credentials, and (b) no process contacts a non-loopback host.
# Usage: scripts/smoke_no_wall.sh [path-to-binary]
set -u
BIN="${1:-target/release/xai-grok-pager}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BIN="$ROOT/$BIN"
[[ -x "$BIN" ]] || { echo "FAIL: binary not found: $BIN"; exit 1; }

SANDBOX="$(mktemp -d /tmp/grok-smoke.XXXXXX)"
LOG="$SANDBOX/net.log"
trap 'rm -rf "$SANDBOX"' EXIT

# Observer: any reqwest client that ignores the sinkhole and tries a real host
# must go through this dead proxy; we log CONNECT/request targets. NO_PROXY
# keeps the intentional loopback sinkhole traffic direct (ECONNREFUSED).
python3 - "$LOG" <<'PY' &
import socket, sys, threading, time
log = sys.argv[1]
srv = socket.socket(); srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
srv.bind(("127.0.0.1", 19999)); srv.listen(8)
def handle(c):
    try:
        data = c.recv(4096).decode("latin1", "replace").split("\r\n")[0]
        if data:
            with open(log, "a") as f: f.write(time.strftime("%T ") + data + "\n")
    finally:
        c.close()
while True:
    c, _ = srv.accept(); threading.Thread(target=handle, args=(c,), daemon=True).start()
PY
PROXY_PID=$!
trap 'kill $PROXY_PID 2>/dev/null; rm -rf "$SANDBOX"' EXIT
sleep 0.3

export HOME="$SANDBOX/home"; mkdir -p "$HOME"
unset XAI_API_KEY GROK_API_KEY 2>/dev/null || true
export HTTP_PROXY=http://127.0.0.1:19999 HTTPS_PROXY=http://127.0.0.1:19999 ALL_PROXY=http://127.0.0.1:19999
export NO_PROXY=127.0.0.1,localhost,::1
export http_proxy="$HTTP_PROXY" https_proxy="$HTTPS_PROXY" no_proxy="$NO_PROXY"

echo "== TUI launch (20s, fake HOME=$HOME, no creds) =="
TERM=xterm-256color timeout -s INT 20 script -qec "'$BIN'" /dev/null >"$SANDBOX/tui.out" 2>&1
TUI_RC=$?
sed -n '1,15p' "$SANDBOX/tui.out"
if grep -qiE "sign in|log in|auth required|choose a login" "$SANDBOX/tui.out"; then
  echo "FAIL: login wall text appeared"; cat "$LOG" 2>/dev/null; exit 1
fi
echo "TUI exit code: $TUI_RC (124=timeout means it was alive & idle: good)"
if [[ "$TUI_RC" != 124 && "$TUI_RC" != 130 ]]; then
  echo "FAIL: TUI died early (rc=$TUI_RC); full output:"; cat "$SANDBOX/tui.out"; exit 1
fi

echo; echo "== Headless prompt with no credentials =="
timeout -s INT 60 "$BIN" -p "hello" </dev/null >"$SANDBOX/p.out" 2>&1
P_RC=$?
tail -12 "$SANDBOX/p.out"
# Without RUST_LOG the sampler's sinkhole retries go to the session log file,
# not stdout; the prompt is expected to stay alive retrying 127.0.0.1:9 until
# the INT timeout. Proof of correct behaviour = log evidence + empty observer.
if grep -rq "127\.0\.0\.1:9" "$HOME/.grok/logs" 2>/dev/null || \
   grep -qiE "refused|connect|127\.0\.0\.1" "$SANDBOX/p.out"; then
  echo "OK: prompt failed locally (sinkhole), not at a grok host"
else
  echo "FAIL: no sinkhole evidence from headless run (rc=$P_RC)"; exit 1
fi

echo; echo "== Network observer (non-loopback attempts would be logged here) =="
if [[ -s "$LOG" ]]; then echo "FAIL: outbound proxy hits:"; cat "$LOG"; exit 1; else echo "OK: zero non-loopback connection attempts"; fi
echo "ALL SMOKE CHECKS PASSED"
