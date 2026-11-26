# Building this fork on a non-Neoverse aarch64 host

`.cargo/config.toml` pins `-C target-cpu=neoverse-v2` for
`aarch64-unknown-linux-gnu` (SpaceXAI's fleet CPU, ARMv9 with SVE/SVE2).
On any CPU without SVE (e.g. Cortex-A78AE, Graviton2, Apple Silicon under
Asahi) such binaries die with **SIGILL before `main`** — even `--version`.

Build for the actual host instead:

```sh
RUSTFLAGS="-C target-cpu=cortex-a78ae -C force-unwind-tables=yes" \
AARCH64_UNKNOWN_LINUX_GNU_JEMALLOC_SYS_WITH_LG_PAGE=12 \
cargo build --release -p xai-grok-pager-bin
```

Notes:
- `RUSTFLAGS` overrides the whole `[target.*.rustflags]` array, so repeat
  `force-unwind-tables=yes`.
- The repo also exports jemalloc `LG_PAGE=16` (64 KiB kernels) via
  `[env]`; on a 4 KiB-page host pass `..._LG_PAGE=12` (real env wins over
  `[env]` unless `force = true`).
- Changing rustflags changes the metadata hash: expect a full rebuild of
  every dependency.
- Find your CPU's flag with `rustc --print target-cpus`; `uname -m` +
  `grep Features /proc/cpuinfo` tell you what the host actually has.

Verify the result with `scripts/smoke_no_wall.sh` (launches the TUI and a
headless prompt in a credential-less fake HOME behind a loopback network
observer; prints `ALL SMOKE CHECKS PASSED`).

## Sinkholed endpoints and their restore switches

By default this fork never contacts grok/x.ai infrastructure. Each sinkholed
endpoint keeps an explicit opt-in for users who want cloud behavior:

| Endpoint | Default | Restore with |
|---|---|---|
| cli-chat-proxy (session inference, models) | `http://127.0.0.1:9/v1` | `GROK_CLI_CHAT_PROXY_BASE_URL` or `[endpoints] cli_chat_proxy_base_url` |
| assets server | `http://127.0.0.1:9` | `GROK_PRODUCTION_ASSET_SERVER_URL` (xai-grok-env) |
| relay / gateway websockets | `ws://127.0.0.1:9/...` | `GROK_PRODUCTION_RELAY_WS_URL` / `GROK_PRODUCTION_GATEWAY_WS_URL` |
| changelog CDN (`x.ai/cli/changelogs`) | `http://127.0.0.1:9/cli/changelogs` | `GROK_CHANGELOG_BASE` |

`XAI_API_BASE_URL_DEFAULT` (`https://api.x.ai/v1`) is **not** sinkholed: it is
only ever contacted when a first-party API key (`XAI_API_KEY` /
`GROK_CODE_XAI_API_KEY`) is explicitly present, which is the BYOK opt-in.
`grok update` still works as an explicit, user-invoked command.

