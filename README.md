# arXivLab (Rust + egui)

Native Linux desktop rewrite of **arXivLab** built with **Rust** and **egui / eframe**, featuring full parity with the original workstation plus automated Linux `.AppImage` builds and GitHub Releases for any arbitrary version number.

## Features

- **arXiv Search & Mailing List Browser**: Query the arXiv Atom API by keyword, title, author, abstract, ID, category, or date range, and browse `new`, `recent`, and `current` category listings (`new`, `cross`, `replacement`).
- **INSPIRE-HEP Literature & HEP Jobs**: Search INSPIRE-HEP literature with citation counts, document types, BibTeX texkeys, and author recids, plus filter open HEP job postings by rank, region, and category.
- **Author Profile Resolution**: Click any author to inspect arXiv paper counts, sample papers, INSPIRE-HEP affiliation/ORCID, and jump directly to arXiv or INSPIRE searches.
- **Local Library & Citation Export**: Persistent XDG library (`library.json`), cached PDFs, tags, notes, and single/batch export to **BibTeX** (`.bib`) and **RIS** (`.ris`).
- **Pure-Rust In-App PDF Viewer & Highlighter**: Rasterizes PDFs directly with `hayro` (no external PDF runtime required), supports 4-color highlight regions, notes, and Markdown highlight export.
- **Zotero Integration**: Push saved papers to Zotero Web API v3 or the local Zotero Desktop connector (`127.0.0.1:23119`).
- **Cloud Sync**: Google Drive Desktop OAuth 2.0 loopback sync, WebDAV (with optional `/pdfs/` upload), Custom HTTP JSON endpoints, and local JSON snapshots.
- **Embedded MCP Mode**: Built-in Streamable HTTP (`/mcp`) and SSE (`/mcp/sse`) server with optional Bearer token auth, interactive sandbox, activity log, and native `--mcp-stdio` CLI mode (`arxivlab --mcp-stdio`).
- **Custom DNS Resolver**: Override OS DNS with Cloudflare, Google, Quad9, OpenDNS, or custom IPv4/IPv6 servers via `hickory-resolver` with live latency probing.

## Building Locally (Linux)

```bash
cargo test
cargo build --release --bin arxivlab
```

Run `--mcp-stdio` directly with the compiled binary:

```bash
./target/release/arxivlab --mcp-stdio
```

## GitHub Actions: Linux AppImage Release (Arbitrary Versioning)

The workflow `.github/workflows/release-appimage.yml` builds, tests, packages `arXivLab-<version>-x86_64.AppImage` + `SHA256SUMS.txt`, and publishes to GitHub Releases:

1. **Manual (`workflow_dispatch`)**: Open **Actions -> Build & Release Linux AppImage (Rust + egui) -> Run workflow** and enter any arbitrary version string (e.g. `v2.3.0`, `2026.12.22`, `3.0.0-rc1`, `phys-edition-1`).
2. **Git Tag Push**:
   ```bash
   git tag v2.3.0
   git push origin v2.3.0
   ```
