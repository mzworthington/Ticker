# Agent Handshake

Standards and lifecycle agents live in `~/.agents` ([Waykit](https://github.com/mzworthington/waykit)).

Start from `~/.agents/AGENTS.md`. Do not bulk-read philosophy, SOPs, or skills. Do not copy the kit routing table into this file.

## ticker notes

- Stack is **Rust** / Cargo. Load `skills/lang-rust` for idioms and hexagonal layout; `lang-rust-review` for crate/diff reviews; `lang-rust-port` when rewriting other languages into Rust.
- Prefer vertical slices and ports-and-adapters; composition root wires adapters.
- Handshake / kit bootstrap: `wk align .`. Community files: `wk doctor .`.

## Toolchain

Pinned in `mise.toml` (`mise install`): rustc/cargo with clippy + rustfmt + `wasm32-unknown-unknown`, Node/pnpm, Pulumi, `bws`, and `worker-build`. Pico target: `mise run install-pico-target`.

MCP: kit `default` in `.cursor/mcp.json`. Do not stack vendor profiles onto that file; use `wk mcp <profile> --project`, then `wk mcp restore --project`.

Before handover: `mise run verify` (or `cargo fmt --check && cargo clippy --workspace --all-targets --all-features -- -D warnings && cargo test --workspace --all-targets && cargo clippy -p ticker-worker --target wasm32-unknown-unknown -- -D warnings && cargo clippy -p sky-worker --target wasm32-unknown-unknown -- -D warnings && cargo check -p ticker-pico --target thumbv8m.main-none-eabihf && cargo check -p sky-pico --target thumbv8m.main-none-eabihf`). ESP32 firmware: `mise run check-esp` after `source ~/export-esp.sh`.
