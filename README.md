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
| `line_received` | INFO | `addr`, `player`, `line` |
| `line_rejected` | WARN | `addr`, `player`, `reason` = `too_long` \| `no_newline`, `bytes` |
| `response_sent` | INFO \| WARN \| ERROR | `addr`, `player`, `response`, `code` |
| `accept_failed` | ERROR | `error` |
| `client_error` | ERROR | `addr`, `error` |
| `spawn_failed` | ERROR | `addr`, `error` |

* `player` is `null` until the connection sends a valid `CONNECT`.
* `code` is `null` on a success response, else the error code.
* `response_sent` level: INFO if `code` is `null`, WARN below 900, ERROR from 900.

For monitoring, rapid connections and command flooding shows as an high count for the same address:

```sh
jq 'select(.level!="INFO")' tap.log
jq -r 'select(.event=="conn_open").addr' tap.log | cut -d: -f1 | sort | uniq -c | sort -rn
jq -r 'select(.event=="line_received").addr' tap.log | sort | uniq -c | sort -rn
```

## Protocol Implementation

Deviations and documentation that differs from the RFC 42TAP

### Error code 400 (added)

The RFC defines no code for malformed input, while RFC:9.3 requires "appropriate
error responses". We add following messages:

| Reply | Sent when |
| --- | --- |
| `ERR 400 UNKNOWN_COMMAND` | command name is not defined by the RFC |
| `ERR 400 BAD_ARGUMENTS` | arguments missing, extra or unparseable |
| `ERR 400 NOT_AUTHENTICATED` | any command except `CONNECT` before authentication |
| `ERR 400 ALREADY_AUTHENTICATED` | `CONNECT` on an already authenticated connection |
| `ERR 400 LINE_TOO_LONG` | line exceeds the limit below |
| `ERR 400 INVALID_ENCODING` | line is not valid UTF-8 |
| `ERR 400 INVALID_CHARACTER` | line contains a control character |

- `error-code = 3DIGIT` (RFC:4.1), the code is three digits as required
- RFC:7.3 declares 4xx non-fatal, so a client from another implementation keeps
  the connection open
- The standard error table (RFC:8.2) already maps `404` to three different
  messages, so one code with several messages follows the RFC's similar errors
- `900`/`901` were rejected: 9xx asks the client to re-establish the connection,
  which would drop a player for a typo

All `400` errors are non-fatal: the server replies and keeps the connection open.

### Line length

RFC:9.4 recommends 1024 bytes per line. The server reads at most 1024 bytes
including the terminating LF, so a command may carry 1023 bytes. The limit is
counted in bytes, not characters, so a line of multi-byte UTF-8 holds fewer
characters.

### Command parsing

- Multi-word arguments are accepted only for these commands: `TAKE`, `DROP`,
  `TALK`, `ATTACK`, `QUEST` (RFC:8.4). `MOVE`, `CONNECT`, `GROUP INVITE` and
  `GROUP JOIN` take a single token (because those are composed commands nnd need a clear delimiter).
- A trailing `\r`, `\n` or `\r\n` is accepted. RFC:4.1 ends a command with `LF`
  while RFC:3's `connect-command` ends with `CRLF`, so both are fine.
- An unknown `GROUP` subcommand responds with `ERR 400 BAD_ARGUMENTS`.
- A control character in the line responds with
  `ERR 400 INVALID_CHARACTER` (RFC:9.2), so ANSI escape sequences
  are refused.
