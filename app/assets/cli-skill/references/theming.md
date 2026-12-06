# Theming: colours, contrast, dark mode

You cannot see how a page looks; measure it. Read the numbers, change the page, read them again.

## 1. Measure first

`vexdom act readTheme '{}'` reports what is actually painted (`maxScan`, `maxPerGroup`, `maxTokens`, `maxSurfaces` cap it):

- `luminance.background`: 0 black, 1 white. This is what the user means by "too bright" or "too dark".
- `colors`, `palette`: hexes on screen grouped into surface, text, border, accent, by area covered. The first surface swatch is the real background.
- `tokens`: CSS custom properties resolved at `:root`. On a token-built page these are the theme; overriding them is the clean way in.
- `scheme.hooks`: dark/light switches the page's own stylesheets define (`.dark`, `[data-theme="dark"]`). A hook means a real theme you can turn on instead of faking one.
- `surfaces.diagram`: the coloured regions with each one's luminance and text contrast; shows the odd panel out.

`vexdom act auditContrast '{}'` scores readability: the share of visible text runs passing WCAG, plus the worst offenders with ratios and selectors. Options: `"level":"AAA"` (default AA), `"target":{"selector":"main"}`, `maxSamples`, `maxFailures`. Take it **before** any change; it only means something next to the same number afterwards.

## 2. Turn their words into a number

| They say | Input to `applyTheme` |
|---|---|
| dark mode, night mode, too bright | `"mode":"dark"` |
| back to normal, undo, revert | `"mode":"revert"` |
| a bit darker / lighter | `targetLuminance` moved ~⅓ of the way from the measured value to 0 or 1 |
| washed out, dull | `saturation` above 1 |
| too loud, calmer, muted | `saturation` below 1 |
| I can't read this | read the audit, change the colours its failures name |

Two small measured steps beat one large blind one.

## 3. Apply on the page's own terms

`vexdom act applyTheme '{"mode":"dark"}'`. Other keys: `background`, `text`, `accent`, `tokens`, `targetLuminance`, `saturation`, `contrast`, `transitionMs`. `strategy` in the result says what it used:

1. `stylesheet`: switched on the page's own hook and set `color-scheme`. Nothing faked: the good outcome.
2. `colors`: your explicit `background`/`text`/`accent`/`tokens` applied as overrides.
3. `filter`: no dark theme of its own, so the document is repainted through a CSS filter. `<html>` becomes a containing block, so `position: fixed` headers and modals can move; images are re-inverted. Tell the user if the page visibly shifts.

When `readTheme` returned tokens, prefer them; the page's rules do the work and fixed positioning stays put:

```sh
vexdom act applyTheme '{"tokens":{"--background":"#0f172a","--foreground":"#e2e8f0"}}'
```

## 4. Confirm it landed

- The result has `before` and `after` (background hex, luminance, body text contrast) and `reachedTarget` when you asked for a luminance. Check them; never report a change you did not measure.
- `readTheme` and `auditContrast` read through an active filter correctly. Re-run the audit and compare scores.
- `reachedTarget: false`: a surface with a hard-coded background fought back. `surfaces.diagram` names it; override its token or set `background`.

## 5. Put it back

- `vexdom act applyTheme '{"mode":"revert"}'` removes everything Vexdom applied (stylesheet, class or attribute, filter). `reverted: false`: nothing to undo. Revert any theme you applied only to test or measure.
- A theme does not survive a reload or navigation: reapply it, and tell the user if they ask why it went away.
- Calls do not stack: each replaces the last, so re-apply with adjusted numbers to iterate.
