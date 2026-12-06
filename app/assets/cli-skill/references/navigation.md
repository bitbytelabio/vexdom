# Navigation and waiting

Commands run on the tab vexdom works in: the active tab, or the one the last `vexdom tab new`, `vexdom tab <id>` or `vexdom window new` moved to. `--tab <id>` on any page command reaches another tab without switching.

## Pages

- `vexdom open https://example.com` (also `goto`, `navigate`) loads a URL; `vexdom back`, `vexdom forward`, `vexdom reload` walk history. Each prints the new tree as a delta.
- `vexdom pushstate /settings` changes a single-page app's route without a reload (Next.js's router when present, else `history.pushState` plus `popstate`). Same origin only; use `vexdom open` to leave the site. Use it when a reload would lose state the user built up.

## Tabs and windows

| Do | Command |
|---|---|
| list tabs (ids, titles, URLs, labels) | `vexdom tab` |
| open a tab and work in it | `vexdom tab new https://docs.example.com --label docs` |
| open one behind | `vexdom act openTab '{"url":"https://docs.example.com","active":false}'` |
| switch | `vexdom tab docs`, `vexdom tab 12` (`t12`); text matches a label, then a title or URL |
| close | `vexdom tab close docs`; bare `vexdom tab close` closes the current tab and follows the browser to the one that comes forward |
| new window | `vexdom window new https://example.com` |
| resize or move the window | `vexdom act resizeWindow '{"width":1280,"height":800}'` (`left`, `top`) |
| maximize, minimize | `vexdom act resizeWindow '{"state":"maximized"}'` (`normal`, `minimized`, `fullscreen`; not with a size) |

- A label is letters, digits, `-` and `_`, starts with a letter, is unique, and is never `t1`-style. Label tabs when a task juggles several sites.
- Refs are per tab: snapshot after switching.
- For a device viewport, emulate instead of resizing (`vexdom skills get emulation`).

## Frames

- A snapshot already shows iframe content with its own refs; act on them directly.
- `vexdom frame @e13` makes later commands run inside that iframe; `vexdom frame main` returns to the top, `vexdom act switchFrame '{"to":"parent"}'` goes up one level. Needed only for commands that work on "the page": `eval`, `wait --text|--fn`, `webmcp`.
- `vexdom act getPageInfo '{"maxPerKind":1}'` lists the frames a document embeds.

## Background tabs (Chromium only)

- `vexdom tab keep live 12` keeps a background tab running at full speed (timers, animations, focus as if in front): a dashboard or a job you watch from another tab.
- `vexdom tab keep frozen 12` pauses a background tab completely; it refuses the visible tab (`TAB_VISIBLE`). Any later command on it thaws it first.
- `vexdom tab keep throttled 12` hands it back to the browser's normal throttling. Put tabs back when the task ends.

## Waiting

- `vexdom wait --text "Order placed"`; also `--url` (a glob: `**` any path, `*` one segment, no wildcard means "contains"), `--load load|domcontentloaded|networkidle`, `--fn "window.ready === true"` (a JavaScript expression that must turn truthy). Every condition given must hold. `--timeout <ms>`: default 10 s, at most 60 s.
- `vexdom wait @e5 --state visible` (`attached`, `hidden`, `detached`) waits for one element.
- `vexdom wait 2000` sleeps (at most 60 s): a last resort.

Wait on what you expect to see, never for a fixed time. After a click that navigates, wait on the new URL or a heading, never on something the old page also had: `vexdom click @e9` then `vexdom wait --url "**/checkout/*"`.
