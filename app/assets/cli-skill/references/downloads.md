# Downloads and uploads

Files move through the Bridge, not through you: you get a path, an id and notes on what arrived, never the bytes.

## Download

- `vexdom download @e6` clicks the link or button that starts the download and keeps the file in `~/vexdom/download/`. It prints the path, size, type, notes on what the file holds, and a `downloadId`. `vexdom download @e6 ./report.csv` also copies it there.
- A direct http(s) link, fetched with the browser's cookies (the user's logged-in session, not an anonymous request): `vexdom act captureDownload '{"url":"https://example.com/r.pdf"}'`. Prefer the button when one exists: many exports have no fetchable URL.
- Started by a menu or a confirmation dialog: `vexdom wait --download ./out.csv` waits for the next download this tab starts. It blocks, so start it in the background, then trigger:

```sh
vexdom wait --download ./out.csv --timeout 300000 > dl.json &
vexdom click @e9
wait; cat dl.json
```

- A download may take 60 s by default, up to 10 min: `--timeout <ms>` on `wait --download`, `"timeoutMs"` in `captureDownload`.
- Report where the file went and what the notes say it holds; claim no more than the notes.

## Find kept files

- `vexdom downloads` lists captured files and where they were saved (`--json`). `vexdom downloads clear` deletes them all: only when the user asks.
- With notes and ids, newest first: `vexdom act listDownloads '{"nameContains":"invoice"}'`.
- Files the user stored in Vexdom themselves, with summaries: `vexdom act listFiles '{}'` (`nameContains` too).

## Upload

- Local files: `vexdom upload @e4 ./cv.pdf` (several allowed; each must exist, else `FILE_NOT_FOUND`).
- A captured download or a stored file, without its bytes passing through you: `vexdom act attachFile '{"target":"e4","downloadId":"…"}'`, or `"fileId"` from `listFiles`. Download here, upload there.
- A custom drop zone hiding the real `<input type="file">`: target the input itself, `vexdom upload "input[type=file]" ./cv.pdf`, or find its ref with `vexdom snapshot --all`.
- Then submit the way the page expects and check the page shows the file.
