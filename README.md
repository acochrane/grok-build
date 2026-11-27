<div align="center">

<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://media.x.ai/v1/website/spacexai-symbol-white-transparent-0c31957f.png">
    <source media="(prefers-color-scheme: light)" srcset="https://media.x.ai/v1/website/spacexai-symbol-black-transparent-6435cf42.png">
    <img alt="SpaceXAI logo" src="https://media.x.ai/v1/website/spacexai-symbol-black-transparent-6435cf42.png" width="96">
  </picture>
  <br>
  📵 Private Grok Build, First Class (<code>grok</code>)
</h1>

**Private Grok Build, First Class** is the privacy-enlisted build of
**Grok Build**, SpaceXAI's terminal-based AI coding agent. Like the original, it
runs as a full-screen TUI that understands your codebase, edits files, executes
shell commands, searches the web, and manages long-running tasks — interactively,
headlessly for scripting/CI, or embedded in editors via the Agent Client
Protocol (ACP). Unlike the original, it phones home to no one.

[Plain English](#plain-english-what-this-fork-changes) ·
[No-wall fork](#no-wall-fork) ·
[Installing the released binary](#installing-the-released-binary) ·
[Building from source](#building-from-source) ·
[Documentation](#documentation) ·
[Repository layout](#repository-layout) ·
[Development](#development) ·
[Contributing](#contributing) ·
[License](#license)

![Grok Build TUI](https://media.x.ai/v1/website/universe-tui-screenshot-6f7a0837.png)

**Learn more about Grok Build at [x.ai/cli](https://x.ai/cli)**

This repository contains the Rust source for the `grok` CLI/TUI and its agent
runtime. It is synced periodically from the SpaceXAI monorepo.

A small `SOURCE_REV` file at the root records the full monorepo commit SHA
for the version of the code present in this tree.

</div>

---

## Plain English: what this fork changes

The stock `grok` is built to do three things behind your back: make you log in,
send usage data home, and check for updates. This fork is the same program with
those three habits removed — grok, recruited into the army of tools that keep
your privacy safe.

### 🚪 The login wall is gone

Upstream, `grok` refuses to open until you authenticate: it launches a browser
and sends you to grok.com (OAuth), or asks for a corporate OIDC sign-in.

Here, a credentials-free auth method called `local` is always present and always
the default, so the TUI opens straight away — no account, no browser, no token.
Any attempt to use the `grok.com` or OIDC methods is refused at the auth layer
rather than opening a browser.

### 🕳️ Every built-in server address points at a dead end

`grok` ships with a list of backend URLs: chat proxy, model registry, changelog,
websocket, telemetry. In this fork they are all **sinkholed** — rewritten to
`127.0.0.1:9`, which is your own machine (the loopback address) at the *discard*
port. That's the network equivalent of a phone number that never answers: the
program still places its usual calls, and every one of them dies harmlessly
inside your own machine. Nothing reaches the internet.

One address stays real: the inference endpoint. Give the program your own API
key and endpoint (`XAI_API_KEY`, or a custom model in `~/.grok/config.toml`)
and traffic goes only there — your key, your endpoint, nobody else in the
middle.

### 📵 Telemetry and auto-update are off

Telemetry — the usage statistics an app reports back to its maker — is aimed at
the same dead address, so nothing gets sent. The background auto-updater is
disabled in the code, so the program never even asks whether a newer version
exists. (`grok update` still works when you run it yourself.)

### ✅ How to check this claim

[`scripts/smoke_no_wall.sh`](scripts/smoke_no_wall.sh) starts the binary with a
fresh empty home directory and zero credentials while a network observer logs
every connection attempt that isn't loopback. It passes when the TUI opens with
no login, headless mode fails locally instead of phoning the vendor, and the
observer records **zero** outbound attempts.

The condensed technical version is the [No-wall fork](#no-wall-fork) section
below; the full details are in commit `5f2e03d3`.

## No-wall fork

This checkout is a **local, no-wall build** of Grok Build. It launches straight
into the TUI with no account, no sign-in, and no telemetry or background traffic
to any SpaceXAI/grok.com service. It is otherwise the same agent: same TUI,
headless mode, ACP, tools, and sessions.

What this fork changes relative to upstream:

- **No login wall.** A built-in `local` auth method (no account required) is
  always advertised, so the pager starts directly in the TUI. The interactive
  `grok.com` / OIDC sign-in flows are removed from the pager and hard-refused
  at the auth boundary.
- **Endpoints default to a sinkhole.** Every production endpoint (chat-proxy,
  models, changelog, websocket, telemetry) points at a discard address and the
  background auto-updater is disabled, so nothing reaches the network by
  default.
- **Inference is opt-in.** To actually use a model, you supply your own
  endpoint and key — either a custom model in `~/.grok/config.toml`
  (see [Custom Models](crates/codegen/xai-grok-pager/docs/user-guide/11-custom-models.md))
  or `XAI_API_KEY` for first-party inference. Outbound requests then go only to
  the endpoint you configured; grok servers are never contacted.

See [`scripts/BUILD-no-wall.md`](scripts/BUILD-no-wall.md) for build notes and
the env/config switches that restore real endpoints, and
[`scripts/smoke_no_wall.sh`](scripts/smoke_no_wall.sh) for a proxy-observer
smoke test that asserts no unexpected network traffic leaves the binary.

> The following upstream sections describe the **stock** product (released
> binaries, official install scripts, default endpoints) and are kept for
> reference; they do not reflect this fork's no-wall behavior.

## Installing the released binary

Prebuilt binaries are published for macOS, Linux, and Windows:

```sh
curl -fsSL https://x.ai/cli/install.sh | bash   # macOS / Linux / Git Bash
irm https://x.ai/cli/install.ps1 | iex          # Windows PowerShell
grok --version
```

See the [changelog](https://x.ai/build/changelog) for the latest fixes,
features, and improvements in each release.

## Building from source

Requirements:

- **Rust** — the toolchain is pinned by [`rust-toolchain.toml`](rust-toolchain.toml);
  `rustup` installs it automatically on first build.
- **[DotSlash](https://dotslash-cli.com)** — required so hermetic tools under
  [`bin/`](bin/) (notably [`bin/protoc`](bin/protoc)) can download and run.
  Install it and ensure `dotslash` is on your `PATH` **before** building:

  ```sh
  cargo install dotslash
  # or: prebuilt packages — https://dotslash-cli.com/docs/installation/
  /usr/bin/env dotslash --help   # sanity check
  ```

- **protoc** — proto codegen resolves [`bin/protoc`](bin/protoc) via DotSlash,
  or falls back to a `protoc` on `PATH` / `$PROTOC`.
- macOS and Linux are supported build hosts; Windows builds are best-effort
  and not currently tested from this tree.

```sh
cargo run -p xai-grok-pager-bin              # build + launch the TUI
cargo build -p xai-grok-pager-bin --release  # release binary: target/release/xai-grok-pager
cargo check -p xai-grok-pager-bin            # fast validation
```

The binary artifact is named `xai-grok-pager`; official installs ship it as
`grok`. On first launch it opens your browser to authenticate — see the
[authentication guide](crates/codegen/xai-grok-pager/docs/user-guide/02-authentication.md).

## Documentation

Full online documentation is available at
[docs.x.ai/build/overview](https://docs.x.ai/build/overview).

The user guide ships with the pager crate:
[`crates/codegen/xai-grok-pager/docs/user-guide/`](crates/codegen/xai-grok-pager/docs/user-guide/)
— getting started, keyboard shortcuts, slash commands, configuration, theming,
MCP servers, skills, plugins, hooks, headless mode, sandboxing, and more.

## Repository layout

| Path | Contents |
|------|----------|
| `crates/codegen/xai-grok-pager-bin` | Composition-root package; builds the `xai-grok-pager` binary |
| `crates/codegen/xai-grok-pager` | The TUI: scrollback, prompt, modals, rendering |
| `crates/codegen/xai-grok-shell` | Agent runtime + leader/stdio/headless entry points |
| `crates/codegen/xai-grok-tools` | Tool implementations (terminal, file edit, search, ...) |
| `crates/codegen/xai-grok-workspace` | Host filesystem, VCS, execution, checkpoints |
| `crates/codegen/...` | The rest of the CLI crate closure (config, MCP, markdown, sandbox, ...) |
| `crates/common/`, `crates/build/`, `prod/mc/` | Small shared leaf crates pulled in by the closure |
| `third_party/` | Vendored upstream source (Mermaid diagram stack) — see below |

> [!IMPORTANT]
> The root `Cargo.toml` (workspace members, dependency versions, lints,
> profiles) is **generated** — treat it as read-only. Prefer editing per-crate
> `Cargo.toml` files.

## Development

```sh
cargo check -p <crate>        # always target specific crates; full-workspace builds are slow
cargo test -p xai-grok-config # per-crate tests
cargo clippy -p <crate>       # lint config: clippy.toml at the repo root
cargo fmt --all               # rustfmt.toml at the repo root
```

## Contributing

> [!NOTE]
> External contributions are not accepted. See [`CONTRIBUTING.md`](CONTRIBUTING.md).

## License

First-party code in this repository is licensed under the **Apache License,
Version 2.0** — see [`LICENSE`](LICENSE).

Third-party and vendored code remains under its original licenses. See:

- [`THIRD-PARTY-NOTICES`](THIRD-PARTY-NOTICES) — crates.io / git dependencies,
  bundled UI themes, and **in-tree source ports** (including openai/codex and
  sst/opencode tool implementations)
- [`crates/codegen/xai-grok-tools/THIRD_PARTY_NOTICES.md`](crates/codegen/xai-grok-tools/THIRD_PARTY_NOTICES.md)
  — crate-local notice for the codex and opencode ports (license texts +
  Apache §4(b) change notice)
- [`third_party/NOTICE`](third_party/NOTICE) — vendored Mermaid-stack index
