# Emulation

Each `vexdom set` command applies one section and leaves the rest as it is. Chromium only; Chrome shows "Vexdom is debugging this browser" until you reset. This is the user's own tab: **always finish with `vexdom set reset`**, even after a failure. It puts everything back and removes the bar.

| Command | Does |
|---|---|
| `vexdom set viewport 400 800 --scale 2 --mobile` | test a breakpoint |
| `vexdom set device "iPhone 15"` | viewport, pixel ratio, touch and user agent of a preset: iPhone 12, 14, 15, 16, 16 Pro, 17, iPad, iPad Pro, Pixel 5, 7, 9, Galaxy S21, S25 (case and spaces ignored; `UNKNOWN_DEVICE` lists them) |
| `vexdom set geo 48.8566 2.3522 --accuracy 50` | the page asks for a position and gets this one (the site may still need the user's permission) |
| `vexdom set offline` / `vexdom set offline off` | every request fails as if the network were gone / restored |
| `vexdom set headers '{"x-feature-flag":"beta"}'` (or `@file`) | extra headers on every request of the tab |
| `vexdom set credentials <user> <pass>` | HTTP basic auth (a staging site's password prompt); merged with headers; the password is never echoed |
| `vexdom set media print` | the print stylesheet (`screen` back) |
| `vexdom set media --color-scheme dark` | `prefers-color-scheme`: `light`, `dark`, `no-preference` |
| `vexdom set media --reduced-motion reduce` | `prefers-reduced-motion`: `reduce`, `no-preference` |
| `vexdom set reset` | undo every emulation on the tab |

- The result echoes what was applied. Most sections take effect at once; headers, credentials and a user agent change apply to the next request, so `vexdom reload` after setting them.
- Several sections in one call: `vexdom act emulate '{"device":"Pixel 9","media":{"colorScheme":"dark"}}'`.

## Typical checks

1. Responsive: `vexdom screenshot` on desktop first, then `vexdom set device "Pixel 9"`, `vexdom reload`, `vexdom screenshot`; compare the two.
2. Dark mode: `vexdom set media --color-scheme dark`, then look; contrast: `vexdom skills get theming`.
3. Offline handling: `vexdom set offline`, act, read the page's error state, then `vexdom set offline off`.

Then `vexdom set reset`.
