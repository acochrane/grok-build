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

[The story](#the-story-for-a-seven-year-old) ·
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

## The story, for a seven-year-old

Once upon a time there was a helpful robot called **Grok Build**. It stood at
the front door and said *"prove you have an account before you come in,"* it
kept a little notebook of everything you did and mailed it to head office, and
it had a phone book full of numbers it liked to call. Then **we recruited grok
into the army of tools that keep your privacy safe** and promoted it to
**Private Grok Build, First Class** — yes, a private *can* be first class;
"Private First Class" (PFC) is a real rank. The promotion came with three
makeovers:

### 🚪 The wall — we took the locked door off

The program used to stand at the door and say **"prove you have an account
before you come in."** It would open a browser and make you log in to grok.com.

We removed that guard. Now there's a built-in way in called `local` that just
says "you're fine, come on in" — no account, no password, no browser. The
program opens right up to the screen where you type. If anything still tries to
drag you to the login page, there's a bouncer that says **no** and turns it
away.

### 🕳️ The sinks — every phone line now goes to a dead phone

The program had a list of phone numbers to call: "where's the chat server?",
"where are the models?", "what's the news?", "where do I send usage reports?"

We rewrote the phone book. **Every number now points at a junk number in the
same building** (address `127.0.0.1`, port 9 — the "discard" port, where calls
ring forever and nobody answers). So the program still *dials*, but nothing
ever leaves your computer. It's like pouring water into a funnel that goes
nowhere: safe, quiet, and the faucet works the same.

The only number kept real: the one for **your own AI key**. If *you* hand the
program your own address and key, it will call only that one place, and
nowhere else.

### 📵 The telemetry — the reporting notebook got thrown away

The program used to keep a notebook of "things the user did" and mail it to the
company, plus it phoned home asking "is there a new version?" every so often.

Now the notebook's mailbox is one of the dead phones above, so **nothing gets
mailed**, and the "is there a new version?" phone is **unplugged completely** —
it never asks on its own.

### ✅ How do we know it's true?

There's a little test ([`scripts/smoke_no_wall.sh`](scripts/smoke_no_wall.sh))
that starts the program with no passwords at all and watches the network with a
sniffer dog. The dog's report: **the TUI starts with no login, and zero calls
left the house.** 🐕

The grown-up version of this story is right below, and the full technical
details are in commit `5f2e03d3`.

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
