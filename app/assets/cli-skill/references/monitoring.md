# Monitoring long tasks, timers, scheduled tasks

## Monitor or timer?

- The page will show when it is done (progress bar, completion phrase, spinner that vanishes) → a **monitor**. Exact, fires the moment it is true.
- Nothing to watch, only a reminder at a time → a **timer** that notifies the user.
- "Tell me when this upload finishes" is a monitor. A real signal beats a timer every time.

## 1. Look before you promise

`vexdom act findProgress '{}'` lists every measurable signal (progress bars with their percent, percent text, spinners, busy regions), each with a selector, plus `titlePercent`.

Empty `candidates` and no `titlePercent`: **do not start a monitor.** Say what the page shows and ask what completion looks like: a phrase that will appear, an element that will vanish, a page it lands on. A phrase allows `text-matches` even with no visible progress. A page that changes only on reload (queue, dashboard, inbox) cannot be monitored.

## 2. Pick the strongest signal (`until`)

- `progressbar`, `progress-element`, `percent-text` → `{"kind":"progress-reaches","target":{"selector":"…"}}`; `threshold` defaults to 100.
- A known phrase → `{"kind":"text-matches","pattern":"upload complete|processing finished"}`; add a `target` on a chatty page.
- A spinner that will go → `element-vanishes`; an element that will come → `element-appears` (both with `target`).
- A percent in the tab title → `{"kind":"title-matches","pattern":"100%|complete"}`.

## 3. Start it, then stop

```sh
vexdom act startMonitor '{"label":"YouTube upload","until":{"kind":"progress-reaches","target":{"selector":"#progress"}}}'
```

- `label`: short, the user sees it in the notification. `timeoutMs`: default 30 minutes (max 4 h); set it comfortably above how long the user says it takes. `tabId` watches another tab.
- The tab is pinned while it runs, unpinned when it ends. One monitor per tab, three at most.
- Tell the user monitoring is active (with the `monitorId`) and end your turn. The browser notifies them; it costs nothing while you are gone. Do not poll `monitorStatus` in a loop.
- Only when your own next step needs the finish: `vexdom act awaitMonitor '{"monitorId":"…","timeoutMs":120000}'` blocks up to `timeoutMs` (max 600000; keep it under your shell's command timeout). `settled: false` is normal: run it again. `EXTENSION_OFFLINE`: the monitor still runs in the browser; reconnect and call again.

## 4. Later asks

- "How's it going?" → `vexdom act monitorStatus '{}'` (or `{"monitorId":"…"}`): phase, percent, ETA, latest log lines. Ended monitors stay listed for a while with their final phase (`done`, `timeout`, or why it ended).
- "Stop watching" → `vexdom act stopMonitor '{"monitorId":"…"}'`. With several running, an omitted id stops nothing and lists them: ask which, then stop by id.

## Timers (reminders)

From the shell a timer can only notify the user; nothing wakes you. `deliver: "agent"` fails with `NO_CONVERSATION`; for recurring work of your own, use your own client's scheduler.

```sh
vexdom act startTimer '{"prompt":"Check the oven","afterMs":1200000,"deliver":"notify","label":"Oven"}'
```

- `prompt` is the notification text. `afterMs`: 30000 (floor) to 86400000 (a day). `repeat: true` repeats every `afterMs`, stopping at `maxRuns` (default 12); set it to cover the wait the user expects.
- Five timers at most (`TIMER_LIMIT`). Tell the user what you scheduled.
- `vexdom act timerStatus '{}'`: fires so far, skipped fires, next due, recent log lines. `vexdom act stopTimer '{"timerId":"…"}'`: an omitted id with several scheduled cancels nothing and lists them.

## Scheduled tasks (the side panel's Schedules)

- `vexdom tasks`: each task, when it runs next, how it last went (`--json`).
- Only when the user asks: `vexdom tasks pause` / `vexdom tasks resume` (one id, or all), `vexdom tasks delete <id>`. An id prefix is enough.
