# Drag and drop

- `vexdom drag @e12 @e20` picks up `@e12` and drops it on `@e20`: reorder a list, move a card between columns.
- Points with no element (a canvas, a spot on a slider track), a mode, timing or trusted events: `vexdom act dragElement '<json>'`, e.g. `vexdom act dragElement '{"from":"e8","toPoint":{"x":540,"y":212}}'`.

| key | |
|---|---|
| `from` / `to` | a ref or a target |
| `fromPoint` / `toPoint` | `{"x":…,"y":…}`, viewport CSS pixels; find them with `vexdom get box @e7` |
| `mode` | `auto` (default), `pointer`, `native` |
| `steps` | moves on the way to the drop point, default 16 |
| `holdMs` | held before moving, default 120 (libraries with an activation delay) |
| `settleMs` | paused on the drop point before release, default 120 |
| `trusted` | real browser pointer events |

## Before you drag

- Both ends must be on screen at the same moment: nothing scrolls mid-drag. `vexdom scrollintoview @e20` so both show, or drag in two shorter hops.
- Snapshot first so you know what the list or board looks like before.

## Modes

`auto` picks one by reading the grabbed element.

- `pointer` presses, moves and releases a pointer: dnd-kit, react-beautiful-dnd, sortable lists, sliders, canvases.
- `native` fires HTML5 `dragstart`/`dragover`/`drop` with a DataTransfer: `draggable="true"` elements, file-drop targets.

If nothing moved, the result's `accepted` says whether the page took the drop; try the other mode.

## When it lands a slot out

The drop point is measured before the drag starts, so a list that reflows as you pass can land one place off. Raise `steps` and `settleMs`, hold longer (`holdMs`), then read the order back.

## When the page ignores it

- `"trusted":true` drags with real browser pointer events: Chromium only, pointer mode only, shows "Vexdom is debugging this browser".
- Full control (a drawn path, a hold, a pause over a target) with the real mouse, Chromium only:

```sh
vexdom mouse move 120 340
vexdom mouse down
vexdom mouse move 400 360 --steps 20
vexdom mouse move 600 300 --human --duration 800
vexdom mouse up
```

A held button stays down between calls. Coordinates are viewport CSS pixels; take them from `vexdom get box`, not from screenshot pixels.

## Check

Always read the result back: the delta, `vexdom snapshot --find <item>` for the new order, or `vexdom screenshot` for a canvas. "The drag ran" is not "the card moved".
