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

## Server Logging

Logs one line per event as JSON on **stdout**. To save it to file, run with `make run-server > tap.log`.

* `ts` is a timestamp in format RFC 3339 UTC.
* Levels meaning: `INFO` general lifecycle, `WARN` client fault, `ERROR` server fault.

```json
{"ts":"2026-12-08T00:02:49.631451663Z","level":"INFO","event":"conn_open","addr":"127.0.0.1:52166"}
```

| Event | Level | Fields |
| --- | --- | --- |
| `server_start` | INFO | `listen_addr` |
| `conn_open` | INFO | `addr` |
| `conn_close` | INFO | `addr` |
| `line_received` | INFO | `addr`, `line` |
| `line_rejected` | WARN | `addr`, `reason` = `too_long` \| `no_newline`, `bytes` |
| `accept_failed` | ERROR | `error` |
| `client_error` | ERROR | `addr`, `error` |

For monitoring, rapid connections and command flooding shows as an high count for the same address:

```sh
jq 'select(.level!="INFO")' tap.log
jq -r 'select(.event=="conn_open").addr' tap.log | cut -d: -f1 | sort | uniq -c | sort -rn
jq -r 'select(.event=="line_received").addr' tap.log | sort | uniq -c | sort -rn
```
