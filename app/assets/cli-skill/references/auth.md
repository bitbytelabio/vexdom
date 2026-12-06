# Auth: log in with a saved account

The password never passes through you. The user saves an account once; you log in by its name, and the Bridge fills the form inside the browser.

## Log in

- `vexdom auth list`: saved accounts (name, login URL, username; never passwords). `vexdom auth show work` shows one.
- `vexdom auth login work` opens the account's login URL, waits for the username and password fields, fills them, clicks submit and reports what happened.
- Then confirm you got in: `vexdom wait --url "*/dashboard"` or `vexdom wait --text "Sign out"`, something only a signed-in user sees. Never report a login that you did not confirm.

| Flag on `auth login` | Does |
|---|---|
| `--no-navigate` | log in on the page already open (after a consent banner, a "Sign in" click, a challenge you cleared); the tab's origin must match the account's URL |
| `--url <u>` | with `--no-navigate`, only constrains the origin |
| `--username-selector`, `--password-selector`, `--submit-selector` | override the fields when the defaults pick the wrong ones |
| `--timeout <ms>` | bounds the waits |
| `--credential-provider <plugin> --item "My App"` | take the account from a credential plugin the user configured instead of the vault |

| Code | Meaning |
|---|---|
| `AUTH_PROFILE_NOT_FOUND` | no such account: check `vexdom auth list` |
| `VAULT_KEY_MISSING` | the vault key is gone: tell the user to restore `VEXDOM_VAULT_KEY` or `~/.vexdom/.vault-key` |
| `PLUGIN_FAILED` | the credential plugin failed: tell the user |

## What you must not do

- Saving an account is the user's job, never yours. A login wall and no account for the site in `vexdom auth list`: ask the user to sign in themselves, or to save the account from their own shell:
  `vexdom auth save <name> --url https://app.example.com/login --username ada@example.com --password-stdin`
  (the password is read from stdin, so it stays off the command line and out of shell history; `--username-selector`, `--password-selector`, `--submit-selector` for unusual forms).
- Never ask the user to paste a password into the conversation.
- One-time codes (SMS, authenticator, email): unless the user already gave you the code, ask them to enter it in the page themselves or to give it to you; then `vexdom fill @e7 "123456"`.
- `vexdom auth delete work` removes an account: only when the user asks.
- A sealed placeholder (`⟦password:…⟧`) already on the page works too: pass it unchanged to `vexdom fill`.

## After a login

`vexdom state save work` keeps the session (cookies and storage) so later tasks can skip the login: the `state` reference.
