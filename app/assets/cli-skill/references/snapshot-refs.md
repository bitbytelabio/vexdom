# Snapshots, refs and locators

## Refs

- A ref (`e5`) names one element in one document of one tab. The same element keeps its number across snapshots; a new element gets the next number; numbers are never reused. `@e5`, `e5` and `ref=e5` all name it.
- Only refs in the tab's latest snapshot are accepted: `UNKNOWN_REF` otherwise, `STALE_REF` once the page has navigated, `NO_SNAPSHOT` before the first. Run `vexdom snapshot`, then act.
- If the exact element is gone but exactly one element with the same role and name exists, that one is used. With duplicates (`nth=…` in the tree) the action is refused.

## Deltas

- After the first snapshot of a tab, `vexdom snapshot` prints only what changed, as hunks numbered by the previous tree's lines: `@ lines a-b replaced by:`, `@ inserted after line n:`, `@ lines a-b removed`; `unchanged` when nothing moved.
- A URL change, different flags or `--full` print the whole tree again.
- Actions that change the page (click, hover, drag, fill, type, insert text, select, check, press, submit, scroll, wait, navigate, pushstate, mouse, dialog answers) wait for the page to load and go quiet, then print the delta they caused: use its refs straight away. A batch prints one delta, after its last page-changing step.

## `vexdom snapshot` flags

| Flag | Does |
|---|---|
| (none) | interactive elements only |
| `--all` | every element |
| `-c` | compact |
| `-d <n>` | depth limit |
| `-s <css>` | one subtree |
| `-u` | show link targets |
| `--find <text>` | only matching lines with their parents; the delta baseline stays |
| `--viewport` | only what is on screen |
| `--full` | the whole tree rather than the delta |
| `--offset <n>` | read on from a cut tree |
| `--json` | `{text, refs:[{ref, role, name}]}` |

- Over 20,000 chars the tree is cut; the note names `offset:N` (`vexdom snapshot --offset N`) and a file holding the whole tree: grep that file. `vexdom snapshot --full > tree.txt` is never cut. Narrowing beats paging.

## Locators: `vexdom find`

No ref, or a ref keeps going stale? Name the element by what it is, then give the command:

- `vexdom find role button click --name Submit` (`--exact` for an exact name match)
- `vexdom find label Email fill "ada@example.com"`, `vexdom find placeholder Search type "shoes"`
- `vexdom find text "Sign in" click`, `vexdom find alt Logo click`, `vexdom find title Close click`, `vexdom find testid save-btn click`
- `vexdom find first ".item" click`, `vexdom find last ".item" hover`, `vexdom find nth 2 ".item" click`
- The command is any element command, or `get`, `is`, `press`: `vexdom find label Email get value`, `vexdom find role checkbox is checked --name Terms`, `vexdom find label Search press Enter`.

## One fact

- `vexdom get text|html|value|count|box|styles <t>`, `vexdom get attr <t> href`, `vexdom get title`, `vexdom get url`.
- `vexdom is visible|enabled|checked <t>` prints `true` or `false`.

## Frames

- Refs inside iframes work like any other; the tree shows the frame's content under its `Iframe` node.
- `vexdom frame @e13` makes later commands run inside that iframe; `vexdom frame main` steps back to the top. Needed only for commands that work on "the page" (`eval`, `wait --text|--fn`, `webmcp`), not for refs.

## Let the user point

When the target is genuinely ambiguous (several things share a label, or the user says "this one" about something you cannot see), ask them:

```sh
vexdom act pickElement '{"hint":"Point at the price you mean"}'
```

It takes over the page and waits up to 60 s (`timeoutMs`) for a click, then returns the element's selector, role, text and a screenshot. Tell the user you are waiting for them to click. Never use it to explore; a new call dismisses a pick already waiting.
