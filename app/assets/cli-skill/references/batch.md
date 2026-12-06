# Batch: several steps in one call

`vexdom batch [--bail] [--json] [--omit-command] "<step>" …` runs steps in order on one connection and prints one line per step, then one delta:

```
1. fillInput ok: {…}
2. clickElement failed: INVALID_TARGET: …
```

The exit code is 1 when any step failed.

## Three ways to give steps

- Arguments, each a command without the leading `vexdom`: `vexdom batch --bail "fill @e7 Ada" "fill @e8 'Ada Lovelace'" "click @e9" "wait --text Saved"`. Double or single quotes inside a step keep words whole; step flags work (`click @e9 --button right`).
- Stdin, one step per line (blank lines and `#` lines skipped). A line is the CLI form, `act <name> '<json>'`, or JSON `{"action","input"}` (a short or `page.` name). Best for JSON inputs, since a heredoc needs no escaping:

```sh
vexdom batch --bail <<'EOF'
fill @e7 "Ada Lovelace"
act selectText '{"search":"Order total"}'
{"action":"clickElement","input":{"target":"e10"}}
EOF
```

- Stdin as a JSON array of string arrays, one array per step: `[["fill","@e7","Ada"],["click","@e9"]]`.

Any action runs as a step through `act`, with no quotes needed when the JSON has none: `vexdom batch "act solveCaptcha {}"`.

## Rules

- `--bail` stops at the first failure; without it every step runs and the output says which failed.
- `snapshot` works as a step; `read`, `screenshot` and `diff` do not (run them on their own).
- Only the last page-changing step asks for a delta, so the batch prints one delta at the end, carrying the refs for your next step.
- Refs follow the single-command rules: they must come from the tab's latest snapshot.
- Batch only steps whose targets you already know. When a step's outcome decides the next one (a login that may fail, a search whose results you must read), end the batch there and look.
- A step that waits for the user's approval holds the batch; `DECLINED` fails that step: stop, do not retry it in a new batch.

## `--json`

An array of `{command, success, result|error}`, one per step; `--omit-command` swaps `command` for `index`. Secrets in results are sealed as in single commands.
