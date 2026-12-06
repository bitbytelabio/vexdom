# Keys, text, the mouse, trusted input

Start with `vexdom fill`, `vexdom type`, `vexdom press` and `vexdom click`. Use these when the page ignores them.

## Insert text without key events

- `vexdom keyboard inserttext "Hello"` inserts at the caret of the focused element, as a paste or an input method would: no key events. Use it for rich editors (Slack, Notion, Google Docs, code editors) that mishandle synthetic keys, or to add to a field without clearing it.
- Into a given field: `vexdom act insertText '{"text":"Hello","target":"e7"}'`.
- Place the caret first: `vexdom act focusInput '{"target":"e7","caret":"end"}'` (`start`, `end`, `all` selects the content).

## Trusted keys (Chromium only)

Pages can tell a script's key event from a person's (`isTrusted`). `--trusted` sends the key through the browser itself:

- `vexdom press Enter --trusted`; a chord: `vexdom press Control+a --trusted` (selects all); `vexdom press @e7 Escape --trusted` focuses `@e7` first.
- Hold a key across calls: `vexdom keydown Shift --trusted`, act, then `vexdom keyup Shift --trusted`.
- `vexdom type @e7 "hello" --trusted`, or `vexdom keyboard type "hello" --trusted` into the focused element: a real key press per character; characters with no key are inserted.

Use it for shortcuts the page handles itself, games, and editors that drop untrusted keys.

## The real mouse (Chromium only)

Viewport coordinates in CSS pixels of the top document. Every event is trusted; each command answers with the delta it caused.

| Command | Does |
|---|---|
| `vexdom mouse move 300 200` | moves there; `--human` a curved, uneven path (`--seed <n>` repeatable, `--steps <n>`, `--duration <ms>`) |
| `vexdom mouse down` / `vexdom mouse up` | press / release; `left` (default), `middle`, `right` |
| `vexdom mouse wheel 400` | `<dy> [dx]`: what maps, zoomable canvases and scroll-jacking pages listen for |

- A held button stays down between calls: down → move → move → up is a drag, a selection or a drawn stroke (see `vexdom skills get drag`).
- Coordinates: `vexdom get box @e5`, aim at the centre. Screenshot pixels are not CSS pixels on a high-density screen, so prefer the box.

## One real click (Chromium only)

`vexdom act trustedClick '{"target":"e5"}'` travels to the element, dwells and clicks with a real browser event: for widgets that only react to genuine pointer movement (hover menus, drag handles, canvas tools).

- `"point":{"x":420,"y":310}` instead of `target` for a spot with no element.
- `"button"` (`left`, `right`, `middle`), `"clickCount":2` double-click, `"modifiers":["meta"]`, `"hoverMs"`, `"holdMs"`, `"moveSteps"`.

## Select text

- `vexdom act selectText '{"target":"e5"}'` selects the element's whole text.
- `vexdom act selectText '{"search":"exact phrase","occurrence":1}'` finds a phrase (case-insensitive) and selects it; `occurrence` picks among repeats, `0` the first.
- Then `vexdom clipboard copy` copies the selection.

Trusted keys, the mouse and `trustedClick` drive the browser's debugger: Chrome shows "Vexdom is debugging this browser" while they run. `UNSUPPORTED` means the browser is not Chromium; tell the user.
