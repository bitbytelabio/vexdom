# Cookies, web storage and the clipboard

## Web storage (the frame in focus)

| Do | Command |
|---|---|
| every localStorage entry | `vexdom storage local` |
| sessionStorage | `vexdom storage session` |
| one entry | `vexdom storage local theme` |
| set | `vexdom storage local set theme dark` |
| remove one | `vexdom storage local remove theme` |
| clear all | `vexdom storage session clear` |

Many apps read storage only when they boot: after a change, `vexdom reload` and look again.

## Cookies

- `vexdom cookies` reads the cookies the browser would send to the tab's URL, HttpOnly ones included; `vexdom cookies get sid` reads one; `--url https://other.example` reads another site's.
- Credential-shaped values (session ids, tokens) come back sealed: you see that a cookie exists and when it expires, never its value.
- Set one: `vexdom cookies set lang en --url https://example.com`. Optional: `--domain`, `--path`, `--secure`, `--http-only`, `--same-site strict|lax|no_restriction`, `--expires <epoch seconds>`.
- `vexdom cookies set --curl cookies.txt` sets every cookie in a file holding a copied curl command, a `name=value; …` cookie header, or a JSON array of `{name, value}` (`--domain`, `--url` apply to each).
- `vexdom cookies clear sid` removes one; bare `vexdom cookies clear` removes every cookie for the URL (`--url` for another). Clearing cookies logs the user out of that site: tell them before you do it.

## Clipboard

- `vexdom clipboard read` returns the clipboard's text; `vexdom clipboard write "text"` puts text on it.
- `vexdom clipboard copy` copies the page's current selection: select first with `vexdom act selectText '{"search":"Order total"}'` (or `{"target":{"selector":"#total"}}`).
- `vexdom clipboard paste` pastes at the caret.
- The clipboard is the user's: read it only when the task is about what they copied, and tell them when you overwrite it.

## Keeping a whole login

To save every cookie and storage entry of a tab and put them back later, use `vexdom state save <name>` and `vexdom state load <name>` (`vexdom skills get state`).
