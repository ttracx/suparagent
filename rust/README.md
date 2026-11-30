# Suparagent — Rust workspace

A Rust rewrite of the Suparagent backend core. This is an early, honest-scope port:
it implements the domain model (agents, threads, turns, approvals, routines, memory,
tasks) with an in-memory store and an axum HTTP API. It is **not** yet a full port of
the Python backend (sandbox/Boat integration, Telegram bot, Postgres migrations,
full auth flow) nor of the Electron desktop app or React Native mobile app.

## Layout

- `crates/core` — domain types (Agent, Thread, Turn, Approval, Routine, MemoryEntry, Task)
- `crates/store` — in-memory store with domain invariants (duplicate agent names,
  approval resolution-once, live agent references)
- `crates/api` — axum HTTP API
- `crates/cli` — `suparagent` binary (`demo`, `serve`)

## Run

```bash
cargo test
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

## Roadmap (honest status)

- [x] Core domain model
- [x] In-memory store with tests
- [x] axum HTTP API with smoke test
- [ ] Postgres/SQLite persistence (replace in-memory store)
- [ ] Auth/session handling
- [ ] Engine runner integration (Claude/Codex)
- [ ] Electron desktop app in Rust
- [ ] React Native mobile app in Rust
- [ ] Telegram bot and sandbox lifecycle
