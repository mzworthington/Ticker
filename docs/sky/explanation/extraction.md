# Extracting Sky Ticker

Sky crates are incubating in this workspace. They must not import `ticker-protocol` train types.

Extract into a dedicated `sky-ticker` repo only after a seven-day field week confirms the product bet:

1. Move `sky-*` crates, `docs/sky`, `infra/sky`, and ESP/Pico install notes.
2. Extract shared HUB75, font, and Bearer helpers if both products still want them.
3. Leave Thameslink crates and `thameslink-ticker.mzworthington.co.uk` unchanged.
4. Give the new repo CI for `cargo fmt/clippy/test`, `worker-build`, and `mise run check-esp`.

Until that field week, keep Sky Ticker in this workspace.
