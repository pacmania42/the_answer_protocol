# Working together

One rule: **never edit a file someone else owns.** Ask them instead.

| Owner | Does | Files |
| --- | --- | --- |
| A | Wire protocol, server networking, logging, CLI client | `crates/tap-protocol/**`, `crates/tap-server/src/main.rs`, `crates/tap-cli/**` |
| B | World data, items, NPCs, combat, quests | `crates/tap-server/src/game.rs`, `world/**` |
| C | GUI client | `crates/tap-gui/**` |

`tap-protocol` is shared by all three binaries, so A holds the pen on it: agree
changes as a group before touching it.

## Commands

```sh
make build        # compile everything
make run-server   # A
make run-client   # A
make run-gui      # C
```

## Branches

One branch each (`feat/a-...`, `feat/b-...`, `feat/c-...`), rebased onto `main`
often.

## Notes

- Find your work: `grep -rn "TODO(B)" crates/`
- `todo!()` compiles fine but panics if called. Replace as you go.
