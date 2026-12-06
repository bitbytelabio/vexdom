# Flows: record a task once, rerun it as requests

Driving the page is right the first time and slow the hundredth. A flow keeps the site's own API requests behind a task (a search, a lookup, a list) and reruns them from the user's tab, with the recorded actions as a fallback. Experimental: a run can fail on a site that changed; then continue in the UI.

## Run one that exists

`vexdom flow list` (`--origin shop.example`) lists saved flows with their params and whether the last run verified. When one matches the task, run it instead of driving the page:

```
vexdom flow run search-items --param q=boots --where brand=Acme --fields name,price --limit 5
```

| Flag | Does |
|---|---|
| `--param k=v` (repeat) | fills a flow parameter |
| `--where f=v` (repeat) | keeps items whose field contains the value, case-insensitive |
| `--fields a,b` | keeps only those fields (dotted paths work) |
| `--limit <n>` | caps the items |
| `--timeout <ms>` | bounds the whole run |
| `--origin <host>` | picks the flow by site |

- The run sends the requests from the user's tab with its cookies (the tab must be on the flow's site); cookie values never leave the browser.
- `verified:true`: the response still has the recorded shape. Unverified or `FLOW_DRIFTED`: the site changed; do the task in the UI and consider recording again.

## Record and save

1. Open the page where the task starts; `vexdom flow record start`. It records the tab's requests (the debugger bar shows; tell the user) and every action you run on that tab.
2. Do the task once with ordinary commands; ideally twice with different inputs, so the values that vary are clear.
3. `vexdom flow record stop`, then `vexdom flow steps`: step number, action, URL, request count, ok or failed.
4. `vexdom flow save search-items --param q=shoes --description "Search the catalog"` keeps the first-party JSON requests and turns each `--param` value (the value you typed) into a parameter. `--from <n> --to <n>` save a range of steps; `--output <id>` picks the request whose response is the result. The report lists the params found on its own and the steps it could not turn into requests, with the reason.

- `vexdom flow record status` says whether a recording runs. `FLOW_NOT_CAPTURING`: start one first.
- Cookies, `authorization` and token or CSRF headers are never saved; credential values in URLs are saved as `<redacted>`.

## Writes

A flow step that changes something (a POST that orders, posts or deletes) is not sent on its own: the run waits for the user's approval. `DECLINED`: stop. `--allow-write all` (or `--allow-write id,id`) sends writes without asking: only when the user asked for exactly that.

## When a run stops

| Code | Do |
|---|---|
| `AUTH_EXPIRED` | the user is signed out: ask them to sign in, then rerun |
| `CREDENTIAL_NOT_SENDABLE`, `REQUEST_SIGNED` | this request cannot be replayed: use the page |
| `RATE_LIMITED` | wait before rerunning |
| `BLOCKED_BY_SITE` | a bot check answered: continue in the UI or let the user clear it |
| `OUTCOME_UNKNOWN` | a write was sent and no answer came: check the site, never resend |
| `WRITE_APPLIED` | the write went through with a different answer: never repeat it |
| `FLOW_NOT_FOUND` | check `vexdom flow list` |

Report what the run answered; never claim a write happened unless the answer says so.
