# Duplicate Hunter

[Deutsch](README.md)

A local application for finding and visualising identical files on Windows and Linux. A shared Rust engine will power a desktop GUI (Tauri 2 / React), a terminal TUI (Ratatui) and a CLI (`dphunt`).

**Status:** the Rust engine, CLI and interactive terminal TUI are implemented in the Docker sandbox: staged BLAKE3 detection, hardlinks, German/English, text/JSON output and SQLite reports. The TUI provides a treemap, duplicate list, search, filters and linked navigation through the shared application logic. The desktop GUI is still to follow. V1 only reads scanned files.

## Development

Requires Git, Docker Desktop with Linux containers and Docker Compose. Rust, Node.js, SQLite and Linux GUI libraries are provided by the development image; host installations are unnecessary for this workflow.

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test-sandbox.ps1
```

This builds the image, checks tools and isolation, and removes its test container. Synthetic fixtures are generated inside the image. The test container has no host mounts, published ports or network connections. Writable working data resides in temporary memory filesystems.

Docker stores images and build cache in its own storage. The application receives no access to personal host files.

Check the application, all 105 Rust tests, five pseudoterminal checks, formatting and Clippy:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test.ps1
```

Scan synthetic demo files and load the saved report in English in the same container:

```powershell
docker compose run --rm --no-deps dev bash /opt/sandbox/demo.sh
```

Try shared analysis with directory and extension filters; copies outside the selected directory stay visible:

```powershell
docker compose run --rm --no-deps dev bash /opt/sandbox/analysis-demo.sh
```

Adding `--json` to this demo outputs the shared view models, including normalised treemap rectangles.

Start the interactive terminal interface with synthetic files (in a terminal, without `-T`):

```powershell
docker compose run --rm --no-deps dev bash /opt/sandbox/tui-demo.sh
```

Arrow keys select, Enter opens, Tab switches between treemap and duplicate list, `f` opens filters, F1 opens help and `q` quits. Append `--language en` for English. All keys and options: [terminal TUI](docs/TUI.md) (German).

This development version only accepts scan roots under `/opt/fixtures` or `/workspace/fixtures`; application databases live under `/workspace/state`. **Fixtures and scan results disappear when the container is removed.** Host scans are not authorised at this stage. Native Windows testing is still pending.

[Project documentation and implementation plan](docs/README.md) (German)

## Licence

Not decided yet. Having reached the first usable CLI milestone, [suitable options](docs/LICENSING_OPTIONS.md) are ready for a later decision (German).
