# Captchas: reCAPTCHA, hCaptcha, Turnstile

The widget sits in a closed shadow root inside a cross-origin iframe, often several frames deep, so `vexdom click` has nothing to aim at. `solveCaptcha` reaches it wherever it is. When a captcha blocks the task, getting past it is part of the task: do it, do not stop to report it.

## 1. Notice it, then act at once

- `vexdom act getPageInfo '{}'` carries a `captcha` field when the page holds one: vendor, whether it is already `solved`, and a `next` step. `solved: true` → carry on.
- Other signs: a page that never finishes ("Checking your browser", "Just a moment…"), a form that refuses without saying why, a checkbox a screenshot shows but no snapshot lists.
- Run `vexdom act solveCaptcha '{}'` straight away. No selectors, no screenshot first, no asking whether to try. It waits for the user's approval; one yes covers every round of the same captcha in this run. `DECLINED`: that is their answer; say so and stop.

## 2. Read the state it returns

| state | do |
|---|---|
| `solved` | `vexdom snapshot` and continue; a form may now need submitting |
| `challenge` | an image challenge waits on you: §3 |
| `pending` | took the click, not settled: wait a few seconds, `vexdom act findCaptcha '{}'`; solve again only if it is back to `idle` |
| `invisible` | scoring captcha (reCAPTCHA v3), nothing to click; if the page still refuses, the site judged the session: say so and stop |
| `needsHuman` | a puzzle Vexdom does not answer (Arkose, AWS WAF, drag-to-fit): §4 |
| `CAPTCHA_NOT_FOUND` | no captcha; the block is something else |

## 3. An image challenge

Vexdom's own vision analyst answers most reCAPTCHA/hCaptcha rounds inside the call. When it cannot, `challenge` carries the prompt, `kind`, `imageWidth`×`imageHeight` and the picture as a data URL. Save and view it:

```sh
vexdom act solveCaptcha '{}' --json > c.json
jq -r '.data.challenge.image' c.json | cut -d, -f2 | base64 -d > challenge.jpg
jq '.data | del(.challenge.image)' c.json
```

View `challenge.jpg`. Answer each round the same way (`--json > c.json`, then both `jq` lines).

- `kind: "tiles"`: each tile is numbered in its corner (1 top-left, counting along rows). Answer with every tile matching `prompt`: `vexdom act solveCaptcha '{"tiles":[1,4,7]}' --json > c.json`. It is the whole selection, not a change; `[]` means none match. `dynamic: true`: picked tiles are replaced and the grid comes back; keep answering, `[]` verifies once none match. For a 4×4 slice of one photo, include every tile showing any part of the object.
- `kind: "points"`: tap positions in pixels on that image, aiming at each thing's centre: `vexdom act solveCaptcha '{"points":[{"x":120,"y":88}]}' --json > c.json`.
- Cannot make it out: `vexdom act solveCaptcha '{"reload":true}' --json > c.json`.
- Repeat until `solved`. `errors` on a result means the last answer was refused: look again more carefully. Several rounds are normal, not a failure.

## 4. When it needs the user

`needsHuman` is the one case to hand over. `vexdom screenshot` to see it, tell the user plainly this one needs them and that they can solve it in the browser window in front of them, then re-check with `vexdom act findCaptcha '{}'` every several seconds until `solved`, and carry on. If they have not after a reasonable while, say you are still waiting rather than looping in silence.

## 5. When it cannot run

- `DEBUGGER_UNAVAILABLE`: Chrome's debugger could not attach, almost always DevTools open on that tab. Ask the user to close DevTools, then retry.
- `UNSUPPORTED` (Firefox, both actions are Chromium-only): ask the user to solve the captcha themselves.
