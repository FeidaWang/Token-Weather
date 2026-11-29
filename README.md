# Token Weather

[简体中文](README.zh-CN.md)

Token Weather shows how much context the current Codex chat is using. The desktop sidebar updates as Codex records token usage, so you can see how much room remains before starting another task. The separate scenario planner estimates whether a task fits within a budget you provide.

## Set up the Codex sidebar

The Rust desktop runtime on `main` is **2.3.1**. It was tested on Apple silicon with ChatGPT Desktop `26.1120.50957` and Codex `0.171.0-alpha.13.2`.

Install Rust and Cargo, then run these commands from the repository root. Use the Codex CLI for the same local profile as the desktop app.

```sh
cargo build --release --locked --manifest-path rust/token-weather-core/Cargo.toml
codex mcp add token_weather_context -- "$PWD/rust/token-weather-core/target/release/token-weather-core" mcp
```

Start a new local Codex chat, ask Codex to show **Token Weather Context**, and expand the tool result into the sidebar. While waiting for the first usage record, the panel shows **Waiting for a reading**. The standard local panel checks for new records about every two seconds while visible and checks again as soon as it becomes visible.

For a custom profile, add `--codex-home /absolute/path/to/profile` before `mcp`. See the [Rust runtime guide](rust/token-weather-core/README.md) for the local preview and optional handover drafts.

## Read the panel

- **Context window** shows the latest recorded request's estimated context usage and the window reported by Codex. Select the weather pill to see the five levels.
- **Token details** switches between the latest request and recorded chat totals. Codex may also report separate 5-hour and weekly account quotas with reset times.
- **Growth per turn** uses recent completed turns. When Codex provides a verified auto-compaction threshold and there is enough history, the panel can estimate how many turns remain.

**Last recorded reading** means the displayed figure comes from an older record. **Reading offline** means the panel's request failed and will retry. If you see **Codex version unsupported**, check whether your Codex build is compatible with the runtime you registered.

## Try the scenario planner

Use the planner to estimate how much room a task and its output might take. With a reference limit of 100,000 tokens, 65,000 already used, a 20,000-token task, and a 5,000-token output reserve, the plan leaves 10,000 tokens.

Run the demo with Python 3.9 or later, then open the loopback URL it prints. The demo starts with sample numbers. Press Ctrl+C to stop it.

```sh
python3 -B mcp/demo/server.py --port 0
```

See the [planner walkthrough](docs/DEMO.md), [MCP setup](docs/LOCAL-SETUP.md), or [self-hosting guide](docs/SELF-HOSTING.md).

## Downloads and support

| Version | Availability |
| --- | --- |
| Rust desktop 2.3.1 | Build from `main` using the setup steps above. |
| Rust desktop 2.1.6 | [macOS Apple silicon ZIP and checksum](https://github.com/FeidaWang/Token-Weather/releases/tag/rust-v2.1.6) |
| Cloudflare planner 1.0.1 | [Package and checksums](https://github.com/FeidaWang/Token-Weather/releases/tag/v1.0.1) |

The desktop runtime reads the local record for the chat selected by Codex and keeps numeric history in memory by default. The planner uses the numbers you provide. For details, see the [privacy policy](docs/PRIVACY.md).

[Report an issue](https://github.com/FeidaWang/Token-Weather/issues) with the desktop and Codex versions, the runtime version, and the status shown in the panel. Keep API keys and private chat records out of public reports.

Maintained by Feida Wang (RSI AI). [Project website](https://feidawang.github.io/Token-Weather/) · [Release notes](docs/RELEASE-NOTES.md) · [Contributing](CONTRIBUTING.md) · [MIT licence](LICENSE) · [Artwork credits](mcp/demo/assets/ATTRIBUTION.md)
