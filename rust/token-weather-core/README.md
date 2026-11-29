# Token Weather Rust runtime

The local stdio MCP server embeds the Codex context panel and reads numerical
weather data for the host-selected chat. Version 2.3.1 supports ChatGPT Desktop
26.1120.50957 on Apple silicon (Codex 0.171.0-alpha.13.2).

## Build and register

Run from the repository root with Rust and Cargo installed.

```sh
cargo build --release --locked --manifest-path rust/token-weather-core/Cargo.toml
codex mcp add token_weather_context -- "$PWD/rust/token-weather-core/target/release/token-weather-core" mcp
```

If a direct MCP registration already exists, update its command to the
new executable. Pass `--codex-home /absolute/path/to/profile` before `mcp` to select
a profile explicitly. The runtime also recognizes `CODEX_HOME` and the Codex
profile containing an installed plugin.

Open **Token Weather Context** in a new local chat. The panel waits for usage and
refreshes as Codex writes token records.

## Preview

```sh
rust/token-weather-core/target/release/token-weather-core serve --demo
```

The printed loopback URL displays sample data. Use
`snapshot --thread-id EXACT_CHAT_ID` to read a real local chat.

## Handover drafts

Run `watch-handover --thread-id EXACT_CHAT_ID --workspace /absolute/source/workspace`
for opt-in reminders. A verified runtime boundary or an explicit advisory
`--planning-limit` enables private drafts in `.codex/token-weather-handover` under
the workspace. Review drafts at a safe milestone before moving work to a new chat.
