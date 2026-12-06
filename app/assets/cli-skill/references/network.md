# Network: routes, HAR, requests

Chromium only (Chrome, Edge, Brave). It attaches the debugger, so Chrome shows "Vexdom is debugging this browser" while it is on. Tell the user when you start, and remove what you set up when you are done.

## Mock or block requests

- `vexdom network route "*/api/items*" --body '{"items":[]}'` answers every matching request of the tab with that response; it never reaches the server.
- Pattern: `*` is a wildcard; without one the URL only has to contain the text.
- Response: `--status <n>` (200 by default), `--body <json|@file>` (JSON gets `application/json`), `--content-type <t>`, `--allow-origin <o>` (answers CORS for that origin, preflights included).
- `vexdom network route "*tracker*" --abort` fails the request instead: test how the page copes with an API that is down, or block a tracker.
- `--resource-type fetch,xhr` limits the route to some types (`document`, `script`, `image`, `stylesheet`, …).
- Response headers: `vexdom act routeNetwork '{"pattern":"*/api/*","response":{"status":200,"body":"{}","headers":{"x-test":"1"}}}'`.
- Routes apply in the order added, only to that tab, from the next request: `vexdom reload` or redo the action after adding one.
- `vexdom network unroute "*/api/items*"` removes one; `vexdom network unroute` removes every route of the tab.
- Never use a route to fake an outcome the user believes is real (a payment, a submitted form): say the page ran against a mock.

## Record a HAR

- `vexdom network har start` records the tab's requests and responses: `--content text` (default) keeps text bodies (JSON, HTML, scripts), `all` every body, `none` only sizes and types.
- Do the task, then `vexdom network har stop ./site.har` writes a HAR 1.2 file (no path: into `~/vexdom/captures/`) and prints its path, size and request count.
- One per tab (`HAR_ACTIVE`); stopping without a start is `NO_HAR_RECORDING`.
- A HAR holds live session data (cookies, tokens, request bodies): treat it as a secret, keep it out of version control, delete it when done. For a task you will repeat: `vexdom skills get flows`.

## Read requests

- `vexdom network requests` lists the tab's requests. The first run starts the capture and says so: nothing before it was recorded; make the page act, then run it again.
- Narrow: `--status 4xx` (`404`, `5xx`, `200-299`), `--filter <text>` (URL contains), `--type fetch,xhr`, `--method POST`; `--clear` forgets what it returned, so the next call shows only what is new.
- Failed and 4xx/5xx first: `vexdom act readNetwork '{"status":"problems"}'`; `"pending"` for requests that never answered.
- `vexdom network request <id>` prints one request with headers, its POST body and the response body. Bodies are refused (`BLOCKED`) unless the user allowed network body reading in Vexdom's guardrails: ask, do not push.
- A long list is cut at 20,000 chars with a note naming a spill file holding all of it: narrow the flags or grep the file.
- Done: `vexdom act stopDiagnostics '{}'`.

Console errors plus failed requests: `vexdom skills get diagnostics`.
