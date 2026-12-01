# Suparagent — Rust workspace

A Rust rewrite of the Suparagent backend core. This is an early, honest-scope port:
it implements the domain model (agents, threads, turns, approvals, routines, memory,
tasks) with an in-memory store and an axum HTTP API. It is **not** yet a full port
of the Python backend (sandbox/Boat lifecycle, Postgres migrations, Telegram bot,
full auth flow) nor of the Electron desktop app or React Native mobile app.

## Layout

- `crates/core` — domain types (Agent, Thread, Turn, Approval, Routine, MemoryEntry, Task)
- `crates/store` — in-memory store with domain invariants (duplicate agent names,
  approvals resolve-once, live agent references). 6 unit tests, all passing.
- `crates/api` — axum HTTP API
- `crates/cli` — `suparagent` binary (`demo`, `serve`)

## Run

```bash
cargo test          # runs the 6 store tests
cargo run -p suparagent-cli -- demo
cargo run -p suparagent-cli -- serve --addr 127.0.0.1:8080
```

## API (default owner via `x-owner-id` header or `?owner_id=`)

- `POST/GET /agents`, `POST /agents/{id}/archive`
- `POST /agents/{id}/threads`, `POST/GET /threads/{id}/turns`
- `POST /agents/{id}/approvals`, `POST /approvals/{id}/resolve`
- `POST /agents/{id}/routines`, `GET /routines`, `POST /routines/{id}`
- `POST/GET /memory` (`?agent_id=` optional)
- `POST/GET /tasks`, `POST /tasks/{id}`

## THOX Branding

- Primary color: `#0066FF`
- Secondary color: `#66CCFF`
- Accent color: `#00A3E0`
- Background: `#F0F4F8`
- Text: `#1A1A1C`
- Font: `"Inter", system-ui, -apple-system, sans-serif` (headings: `"DM Sans"`)

See `rust/crates/api/examples/` for:
- `thox_demo.json` — demo requests and THOX color/typography spec
- `thox_api_svg.svg` — endpoint chart with THOX branding

## Roadmap (honest status)

- [x] Core domain model
- [x] In-memory store with tests
- [x] axum HTTP API with smoke test
- [ ] Postgres/SQLite persistence (replace in-memory store; `StoreOps` trait defined in `suparagent-store` for impl swap)
- [ ] Auth/session handling
- [ ] Engine runner integration (Claude/Codex subprocess orchestration)
- [ ] Electron desktop app in Rust (Tauri/iced)
- [ ] React Native mobile app in Rust (dioxus/rust-native)
- [ ] Telegram bot and sandbox lifecycle

## License

Apache-2.0
