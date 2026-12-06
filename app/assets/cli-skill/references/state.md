# Saved state and page diffs

## Save and restore a session

| Do | Command |
|---|---|
| keep the tab's cookies + localStorage/sessionStorage | `vexdom state save work` |
| put them back (the tab first goes to the saved origin) | `vexdom state load work` |
| list saved states | `vexdom state list` |
| what one holds: counts only, never values | `vexdom state show work` |
| rename | `vexdom state rename work work-old` |
| delete one / all | `vexdom state clear work`, `vexdom state clear --all` |
| delete old ones | `vexdom state clean --older-than 30` |

- Names: letters, digits, `-`, `_`. Files live in `~/.vexdom/states/`. `--tab <id>` saves or loads another tab.
- Values that read as credentials are sealed in the file: they are released only into the browser session that sealed them.
- After `load`, run `vexdom reload` (or `vexdom open <url>`), then confirm it worked: something only a signed-in user sees (`vexdom wait --text "Sign out"`). A server-side session that expired stays expired; say so rather than claim you are signed in.
- Loading replaces the site's current cookies: tell the user first when they are signed in there as someone else.
- Use it to log in once and reuse the session, or to reset a test to a known start. Logging in from scratch: `vexdom skills get auth`.

## What changed

- `vexdom diff snapshot`: the tree now against the last snapshot of the tab: what appeared, disappeared or changed text, refs ignored. `-s <sel>` one element, `-c` compact, `-d <n>` depth. Use it after a long wait or a background update, when you did not act and so got no delta.
- `vexdom diff snapshot --baseline before.txt`: against a saved tree. Make one with `vexdom snapshot --full > before.txt`.
- `vexdom diff screenshot --baseline before.png`: pixels, with the share that differ. `-o diff.png` writes the difference image, `--threshold 0.1` (0–1) is the colour distance under which pixels count as equal, `-s <t>` one element, `--full` the whole page. Make the baseline with `vexdom screenshot -o before.png`.
- `vexdom diff url https://staging.example/x https://example.com/x`: two pages' trees side by side; `--screenshot` compares pixels too, `--full` whole pages. Good for staging against production, or before and after a deploy.

Report the change in words ("the price went from $12 to $15; a 'Sold out' badge appeared"), not the raw diff.
