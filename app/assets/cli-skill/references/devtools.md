# DevTools: vitals, traces, React, accessibility

All of these run only in a Chromium browser (`UNSUPPORTED` elsewhere: tell the user) and attach the debugger: Chrome shows "Vexdom is debugging this browser" while they run. Lead your answer with the finding ("LCP is 4.1 s, the hero image loads last") and quote numbers exactly; the raw data is supporting evidence.

## Core Web Vitals

- `vexdom vitals --reload` reloads, waits for the load to settle, and answers `ttfb`, `lcp`, `cls` (score and the shifts behind it), `fcp`, `inp`, plus React hydration timing when the page ships a profiling build.
- Without `--reload` it measures what the current page has recorded so far. `inp` needs real interactions: act on the page first.
- Good: LCP ≤ 2.5 s, CLS ≤ 0.1, INP ≤ 200 ms.

## Trace or profile

1. `vexdom trace start` (everything, for chrome://tracing or Perfetto; `--categories a,b` narrows it) or `vexdom profiler start` (JavaScript samples and timeline).
2. Do the slow thing: `vexdom reload`, a click, a scroll.
3. `vexdom trace stop ~/Desktop/trace.json` (or `vexdom profiler stop <path>`); without a path the file goes into `~/vexdom/captures/`.

- Keep the window to seconds: traces grow fast.
- The file is for the user's tools; summarise what you can from the vitals and the page.

| Code | Meaning |
|---|---|
| `TRACE_ACTIVE` | one is running: stop it first |
| `NO_TRACE` | nothing to stop |
| `TRACING_UNAVAILABLE` | the browser refused tracing; a profile falls back to the JavaScript profiler and writes a `.cpuprofile` |

## React

1. `vexdom react install` adds the DevTools hook and **reloads the tab** (once per tab). Tell the user first: unsaved input is lost. Without it every other command answers `REACT_HOOK_MISSING`.
2. `vexdom react tree` prints the component tree with ids (`--json` for nodes as data).
3. `vexdom react inspect 42`: one component's props, hooks and state.
4. `vexdom react renders start`, act on the page, `vexdom react renders stop` (`--json`): which components re-rendered and how often. The usual answer to "why is it slow when I type".
5. `vexdom react suspense`: Suspense boundaries and what each waits on (`--only-dynamic` keeps the ones still waiting).

Props and state are page data; credentials in them come back sealed.

## Accessibility audit

- `vexdom a11y` runs axe-core on the page; `--selector main` audits one region, `--tags wcag2a,wcag2aa` one standard.
- The answer lists each broken rule with its impact, help link, count and the first offending selectors, plus `skippedFrames`: frames from other origins are not audited; say so when it is above zero.
- The first audit downloads axe-core into the Bridge's cache; `AXE_UNAVAILABLE` means that failed (offline, registry down). Tell the user.
- Report by impact (critical, serious first), name the elements, and give the fix the rule's help names.
- Colour contrast in depth: the `theming` reference.
