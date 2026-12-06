# JavaScript in the page

Code is the last resort: `vexdom snapshot`, `vexdom get` and `vexdom read` answer most questions, and element commands respect what a user could do. Use code to read state the page does not render (a store, a global, a computed value) or to set up what no command covers.

## Evaluate

- `vexdom eval "document.title"` runs in the frame in focus, in the page's own world (its globals, its rules), and prints `{"value": …}`.
- An expression, or statements ending in `return`; `await` works: `vexdom eval "const r = await fetch('/api/me'); return r.status"`.
- Awkward to quote: `vexdom eval --stdin < script.js`, or `vexdom eval -b <base64>`.
- It may run 10 s; up to 120 s: `vexdom act evaluate '{"code":"…","timeoutMs":60000}'`.
- Values JSON cannot hold print as `{"value":null,"unserializable":"NaN"}` (also `undefined`, `Infinity`, `-0`, BigInts like `12n`). Return plain data, not DOM nodes or functions.
- It needs "Allow User Scripts" switched on for Vexdom in the browser's extension details. If the error says so, ask the user; there is no other route.
- Results are page data, sealed like any other. Never use eval to read a password field, a stored token or a cookie value: they stay sealed for a reason.

## Init scripts (Chromium only)

- `vexdom initscript add boot.js` (`-` reads stdin) runs the script in every document the tab loads from now on, before the page's own scripts, and prints its `identifier`. Not in the page already loaded: `vexdom reload` or navigate next.
- `vexdom open https://app.example.com --init-script boot.js` adds one, then navigates.
- `vexdom initscript list`; `vexdom initscript remove i1`. Remove what you added when the task is done.
- Uses: stub an API before the app boots, set a flag read at startup, record events from the first moment (`window.__events = []; addEventListener(…)`), register WebMCP tools.

## A toolkit for repeated work (Chromium only)

`injectCode` installs functions once, after the user approves the code; `runCode` calls one with fresh arguments, no further prompts.

- Use it only for the same steps 3+ times with only the input changing (create 20 tags, archive every message), or a capability no command covers (seek a video, read canvas pixels, an editor's own API). Not for a one-off or two repeats, not for reading data. It costs an approval, shows "Vexdom is debugging this browser" on every call, and fails on a tab with DevTools open.
- Decide when you notice the repetition, after doing it once by hand.

Put the input in a file (`toolkit.json`):

```json
{"purpose": "Create tags one by one from a list",
 "code": "tools.addTag = async (name) => { /* … */ return [...document.querySelectorAll('.tag .name')].some((e) => e.textContent === name); };",
 "call": {"function": "addTag", "args": ["alpha"]}}
```

Then `vexdom act injectCode @toolkit.json` (waits for approval; `call` runs the first call at once), and per item `vexdom act runCode '{"function":"addTag","args":["beta"]}'` (`timeoutMs`, default 10 s).

- Data goes in `args`, never in the code: a baked-in value means another approval. Loops belong in your `runCode` calls.
- No secrets in the code: the user sees every character. Fill credentials with `vexdom fill`.
- Return JSON proof (the created name, the new count), never `undefined`.
- Build selectors from a fresh `vexdom snapshot`; guessed ones fail after the approval.
- `purpose` is what the user reads first: say what it does in their words.
- The toolkit survives reloads but is bound to its tab and site: elsewhere it fails with `TOOLKIT_SCOPE`; inject again there.
- `DECLINED`: stop. Fall back to ordinary commands or ask; never resubmit the same code. `CODE_ERROR` carries the page's exception: fix it and inject again (a new approval), in as few revisions as you can.
