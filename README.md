# the_answer_protocol

## Architecture

```
┌─────────────┐  ┌─────────┐  ┌─────────┐
│ tap-server  │  │ tap-cli │  │ tap-gui │
└──┬───────┬──┘  └────┬────┘  └────┬────┘
   │       │          │            │
   │  ┌────▼───────┐  │            │
   │  │ tap-engine │  │            │
   │  └────┬───────┘  │            │
   │       │          │            │
┌──▼───────▼──────────▼────────────▼────┐
│             tap-protocol              │
└───────────────────────────────────────┘
```

| Crate | Kind | Role |
| --- | --- | --- |
| `tap-protocol` | lib | RFC 42TAP wire format. No I/O, no dependencies. |
| `tap-engine` | lib | World, items, NPCs, combat, quests. No networking. |
| `tap-server` | bin | TCP sockets, threads, event fan-out. |
| `tap-cli` | bin | Terminal client. |
| `tap-gui` | bin | Graphical client. |

Arrows point to what a crate depends on.
