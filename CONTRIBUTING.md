# Working together

Never edit a file someone else owns. Open an issue or ask.

| Owner | Scope | Files |
| --- | --- | --- |
| A | Protocol, server networking, CLI | `crates/tap-protocol/**`, `crates/tap-server/src/main.rs`, `crates/tap-cli/**` |
| B | World, items, NPCs, combat, quests | `crates/tap-server/src/game.rs`, `world/**` |
| C | GUI | `crates/tap-gui/**` |

`tap-protocol` is shared by all three binaries: agree changes as a group first.

## Git rules

Breaking these scores 0. Run `make lint` before every push.

| | |
| --- | --- |
| Commit | `type(scope): lowercase summary` ([Conventional Commits](https://www.conventionalcommits.org/)) |
| Types | `feat` `fix` `docs` `test` `refactor` `chore` |
| Scopes | `protocol` `server` `cli` `gui` `world` `build`; omit for repo-wide changes |
| Size | One logical change per commit. If the summary needs "and", split it. |
| Branch | `type/slug`, same type as the commit: `feat/tcp-echo`. Scratch branches are checked too |
| Into `main` | PR + 1 review, merged by a teammate with a merge commit. Never squash. |
| `main` into branch | `git rebase`. Never `git merge`. |

Rebase away your own fix-up noise (`oops`, `typo`) before pushing. Real development
steps must survive — the evaluator checks that each commit matches its diff.

## Workflow

```sh
git config pull.rebase true          # once per clone
git switch main && git pull
git switch -c feat/tcp-echo
# work; commit each logical step
git fetch origin && git rebase origin/main
git push -u origin feat/tcp-echo     # --force-with-lease after a rebase
```

Open the PR with `Closes #<issue>`. A teammate reviews and merges it.

## Board

One issue = one branch = one PR. Split big issues into sub-issues.
Assignees and milestones say who and when; the only labels are
`area:protocol|server|cli|gui|world`, `needs-decision`, `blocked`.

`Backlog → Ready → In progress → In review → Done`. *Ready* needs a "Done when"
line and no open blocker. Max 2 cards in progress each.

## Example

- **Issue #4** "Send the protocol greeting on connect" — `area:server`, M1, assigned to A
- **Done when** `nc localhost 4242` prints `OK hello proto=1`

```sh
git switch -c feat/handshake
git commit -m "feat(server): send protocol greeting on connect"
git commit -m "feat(server): handle CONNECT and QUIT"
git push -u origin feat/handshake
```

PR body `Closes #4`. B reviews and merges.

## Commands

```sh
make build        # compile everything
make test
make lint         # fmt, clippy, gitinette
make clean
make run-server
make run-client
make run-gui
```

## Notes

- Find your work: `grep -rn "TODO(B)" crates/`
- `todo!()` compiles but panics if called. Replace as you go.
