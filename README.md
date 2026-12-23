# arXivLab (Tauri v2 + Pure Rust)

A modern native Linux research workstation for **arXiv**, **INSPIRE-HEP** (Literature & Jobs Board), **Interactive PDF.js Studio**, **Separate-Page / Separate-Window PDF Reader**, **Zotero**, **Cloud Sync** (WebDAV, Custom HTTP, Google Drive OAuth), **Custom DNS**, and **MCP AI Agent Integration**.

## Architecture

- **Desktop Shell & Backend (`src-tauri/`)**: Tauri v2 + pure Rust (`tokio`, `reqwest`, `hickory-resolver`, `axum`, `roxmltree`, `scraper`, `rfd`) with zero Node.js runtime dependency inside the released `.AppImage`.
- **Modern Frontend (`src/`)**: React 19, Tailwind CSS v4, `pdfjs-dist` interactive HiDPI canvas & text-selection highlights (Amber, Emerald, Sky, Rose + box-region mode), and a dedicated **Separate Page / Separate Window** PDF viewer (`?pdfPage=1&paperId=...`).
- **Companion Dev Server (`server.ts`)**: Express + Vite middleware for browser development and live UI verification on port `3000`.

## Building & Running Locally

### Web / Browser Companion Mode
```bash
npm install
npm run dev
```

### Tauri Desktop Mode (requires Rust toolchain + WebKitGTK 4.1)
```bash
cargo tauri dev
```

### Creating a Linux AppImage Release (Arbitrary Version)
Push any Git tag (SemVer or arbitrary calendar/custom label) or trigger **Build & Release Linux AppImage** via `workflow_dispatch`:
- `git tag v2.3.0 && git push origin v2.3.0`
- `git tag 2026.12.23 && git push origin 2026.12.23`

The workflow runs on `ubuntu-22.04`, builds `arXivLab-<version>-x86_64.AppImage` + `SHA256SUMS.txt`, and publishes it to GitHub Releases.
