# Duplicate Hunter

[Deutsch](README.md)

[![Tests passed on aa852c5](https://img.shields.io/badge/Tests%20%28aa852c5%29-passed-2ea44f)](https://github.com/DaniWunderlich/DuplicateHunter/actions/runs/47169641507)
[![Rust](https://img.shields.io/badge/Rust-2024-000000?logo=rust&logoColor=white)](Cargo.toml)
[![TypeScript](https://img.shields.io/badge/TypeScript-6-3178C6?logo=typescript&logoColor=white)](apps/desktop/package.json)
[![Tauri](https://img.shields.io/badge/Tauri-2-24C8D8?logo=tauri&logoColor=white)](apps/desktop/src-tauri/Cargo.toml)
[![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)](apps/desktop/package.json)
[![Platforms: Windows and Linux](https://img.shields.io/badge/Platforms-Windows%20%7C%20Linux-0078D4)](docs/ACCEPTANCE.md)
[![Languages: German and English](https://img.shields.io/badge/Languages-DE%20%7C%20EN-4B5563)](docs/DESKTOP.md)

A local application for finding and visualising identical files for Windows and Linux. A shared Rust engine powers a desktop GUI (Tauri 2 / React), a terminal TUI (Ratatui) and a CLI (`dphunt`). Automated application checks run in isolated Linux Docker containers and natively on disposable Windows VMs.

**Status:** the Rust engine, CLI, terminal TUI and desktop GUI are implemented in the Docker sandbox: staged BLAKE3 detection, hardlinks, German/English, text/JSON output and SQLite reports. Both interfaces provide a treemap, duplicate list, search, filters and linked navigation through shared application logic. The GUI adds light/dark appearance and resource settings. V1 only reads scanned files.

## Screenshots

Both interfaces show a scan of synthetic sample files. The screenshots use the German interface.

### Desktop GUI

**Treemap showing storage usage by directory**

![Treemap showing storage usage by directory](docs/screenshots/gui-treemap.png)

**Duplicate groups with filters and potential savings**

![Duplicate groups with filters and potential savings](docs/screenshots/gui-duplicates.png)

**Storage explorer file search with a query and wildcard**

![Storage explorer file search with a query and wildcard](docs/screenshots/gui-file-search.png)

**File age and storage shares in the storage explorer**

![File age and storage shares in the storage explorer](docs/screenshots/gui-file-age.png)

### Terminal TUI

**Treemap showing directories and duplicate shares**

![Treemap showing directories and duplicate shares](docs/screenshots/tui-treemap.jpg)

**Duplicate groups with file locations and a BLAKE3 hash**

![Duplicate groups with file locations and a BLAKE3 hash](docs/screenshots/tui-duplicates.jpg)

**Filter dialog for search text, minimum size, extension and directory**

![Filter dialog for search text, minimum size, extension and directory](docs/screenshots/tui-filters.jpg)

**Storage usage and file count by file type**

![Storage usage and file count by file type](docs/screenshots/tui-file-types.jpg)

## Development

Requires Git, Docker Desktop with Linux containers and Docker Compose. Rust, Node.js, SQLite and Linux GUI libraries are provided by the development image; host installations are unnecessary for this workflow.

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test-sandbox.ps1
```

This builds the image, checks tools and isolation, and removes its test container. Synthetic fixtures are generated inside the image. The test container has no host mounts, published ports or network connections. Writable working data resides in temporary memory filesystems.

Docker stores images and build cache in its own storage. The application receives no access to personal host files.

Check the CLI/TUI, Rust tests, five pseudoterminal checks, formatting and Clippy:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test.ps1
```

Additionally check the desktop GUI, the entire Rust workspace, Playwright and real native Tauri/WebKit integration:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test-desktop.ps1 -ExportScreenshots
```

The GUI runs on a virtual display inside the container. Generated screenshots can be copied to `.tmp/desktop-screenshots/` without mounting a host directory into the application. Architecture and usage: [desktop GUI](docs/DESKTOP.md) (German).

Validation status, 3 December 2026: Linux passed 141 Rust tests, twelve browser tests, five terminal processes, three report-comparison tests and native Tauri integration. Windows passed 79 Rust tests, the native CLI, three ConPTY sessions and the real Tauri/WebView2 GUI. CI checks both platforms and compares their independently generated reports. Actual run evidence and remaining limits: [acceptance matrix](docs/ACCEPTANCE.md) (German).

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

The standard Linux development build only accepts scan roots under `/opt/fixtures` or `/workspace/fixtures`; application databases live under `/workspace/state`. **Fixtures and scan results disappear when the container is removed.** Windows CI likewise uses separate, run-specific fixture/state directories on a disposable VM.

An explicitly built [native preview](docs/NATIVE_PREVIEW.md) (German) adds freely chosen directories, a native folder picker and persistent reports shared by the CLI, TUI and GUI. Export Linux binaries without installing a host toolchain:

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/build-native.ps1 -Platform Linux
```

Run `scripts/test-desktop.ps1 -NativePreview` to check this regular application variant in the isolated container with synthetic data. The Windows build is prepared and requires existing MSVC, Rust and Node tools; the [acceptance matrix](docs/ACCEPTANCE.md) records the actual platform validation status (German).

The initial push to `main` is complete. Further changes use pull requests with Linux/Windows tests, platform comparison and squash merging. [CI and contribution workflow](docs/CI.md) describe the checks and the plan limitation affecting branch protection (German). [Current CI runs](https://github.com/DaniWunderlich/DuplicateHunter/actions/workflows/validate.yaml).

[Project documentation and implementation plan](docs/README.md) (German)

The TreeSize/DH ideas were checked against the code on 3 December 2026: [feature status and gaps](docs/FEATURE_AUDIT.md), [prioritised slice plan](docs/FEATURE_ROADMAP.md) (German). E01–E06 are implemented: source discovery, optional allocated sizes, scan options, a storage explorer, statistics and general file search through `dphunt inspect`. [Usage and limitations](docs/STORAGE_EXPLORER.md) (German). Scan comparisons and additional export formats are planned; the application remains read-only.

## Licence

Not decided yet. Having reached the first usable CLI milestone, [suitable options](docs/LICENSING_OPTIONS.md) are ready for a later decision (German).
