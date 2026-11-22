# Duplicate Hunter

[Deutsch](README.md)

A local application for finding and visualising identical files on Windows and Linux. A shared Rust engine will power a desktop GUI (Tauri 2 / React), a terminal TUI (Ratatui) and a CLI (`dphunt`).

**Status:** planning and Docker development environment. The scanner and interfaces have not been implemented yet. V1 will only read scanned files.

## Development

Requires Git, Docker Desktop with Linux containers and Docker Compose. Rust, Node.js, SQLite and Linux GUI libraries are provided by the development image; host installations are unnecessary for this workflow.

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/test-sandbox.ps1
```

This builds the image, checks tools and isolation, and removes its test container. Synthetic fixtures are generated inside the image. The test container has no host mounts, published ports or network connections. Writable working data resides in temporary memory filesystems.

Docker stores images and build cache in its own storage. The application receives no access to personal host files.

[Project documentation and implementation plan](docs/README.md) (German)

## Licence

Not decided yet. Licence options will be revisited after the first usable CLI milestone.
