# SS_META / VTA 0.3.0

Java Android host + Rust **VTA** engine. GPL-3.0-or-later.

## Status

| Feature | Status |
|---------|--------|
| UI, logging, settings | Implemented |
| Runtime state machine | Implemented + tested |
| **Controller editor** | Implemented (Java UI) |
| **Profile JSON v2** | Implemented + tested |
| **Touch router / actions** | Implemented + tested |
| Graphics GPU init | Not implemented (selection only) |
| System OpenXR runtime | Not implemented |
| Quest compatibility | Not implemented |

## Open editor

Overflow menu → **Controller editor** (landscape).

## Tests

```bash
cd rust && cargo test
# 25 tests expected
```

See [docs/VTA.md](docs/VTA.md).
