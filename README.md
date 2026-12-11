# Heartping 💌

A tiny app to send a "ping" — a heart, a *miss you*, or a short custom message — to your partner's iPhone.

This is a learning project: a **Rust** backend and shared core, with a **SwiftUI** iOS app on top.

## Architecture

```
heartping/
├── core/     Rust library: protocol types shared by server and app (exposed to Swift via UniFFI — planned)
├── server/   Rust relay server (axum + WebSocket) with offline queueing
└── ios/      SwiftUI app (coming next)
```

```
 iPhone (SwiftUI)  ──WebSocket──▶  heartping-server  ──WebSocket──▶  partner's iPhone
        │                              │
   heartping-core                in-memory queue for
   (Rust, via UniFFI)            offline recipients
```

**Store-and-forward:** if the recipient is offline, the server queues the ping and delivers it as soon as they connect.

## Protocol

JSON messages over a WebSocket at `/ws`.

Client → server:

```json
{"op":"hello","user":"patrick"}
{"op":"send","to":"lei","kind":{"type":"heart"}}
{"op":"send","to":"lei","kind":{"type":"miss_you"}}
{"op":"send","to":"lei","kind":{"type":"custom","text":"goodnight"}}
```

Server → client:

```json
{"op":"welcome","user":"lei","queued":2}
{"op":"ping","ping":{"id":"…","from":"patrick","to":"lei","kind":{"type":"heart"},"sent_at_ms":1797010178270}}
{"op":"ack","id":"…","status":"queued"}
{"op":"error","message":"send `hello` first"}
```

## Running locally

Requirements: Rust (via [rustup](https://rustup.rs)).

```bash
cargo test                      # run the protocol tests
cargo run -p heartping-server   # start the server on ws://127.0.0.1:3000/ws
```

Set `HEARTPING_ADDR` to listen elsewhere (e.g. `0.0.0.0:3000` to reach it from a phone on the same Wi-Fi) and `RUST_LOG=debug` for more logs.

### Try it without the app

With [websocat](https://github.com/vi/websocat) (`brew install websocat`), open two terminals:

```bash
# Terminal 1 — you
websocat ws://127.0.0.1:3000/ws
{"op":"hello","user":"patrick"}
{"op":"send","to":"lei","kind":{"type":"heart"}}

# Terminal 2 — your partner, connecting later
websocat ws://127.0.0.1:3000/ws
{"op":"hello","user":"lei"}
```

The second terminal receives the queued heart as soon as it says hello.

## Roadmap

- [x] Shared protocol types with validation and tests
- [x] WebSocket relay server with offline queueing
- [ ] Persist queued pings (SQLite) so they survive restarts
- [ ] Expose `heartping-core` to Swift with UniFFI
- [ ] SwiftUI app: pick a ping, send it, see delivery status
- [ ] Pairing codes + auth tokens (right now anyone can claim any user id)
- [ ] End-to-end encryption between the two phones
- [ ] Push notifications via APNs
- [ ] Couple customizations (custom pings, themes)

## Security notes

This is an early prototype: there is **no authentication yet**, so it should only run on localhost or a trusted network. Inputs are validated (user ids, message length) and per-user queues are capped to limit memory use.

## License

MIT
