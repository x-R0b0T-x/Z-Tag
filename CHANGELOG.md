# Changelog

All notable changes to **Z-Tag** are documented in this file.

## [v1.0.1] - 2027-01-02

### Changes since version 1.0.0

#### Fixes
- **Single-Instance Multi-File Opening**: Added `tauri-plugin-single-instance` so selecting multiple audio files in Windows Explorer and clicking **Z-Tag** in the context menu now merges all selected files into a single window instead of opening one window per file.

## [v1.0.0] - 2026-12-29

### Added
- **Portable Windows Application**: Standalone `Z-Tag.exe` (~18.7 MB) powered by Rust + Tauri v2 with zero installer and zero external runtime dependencies (.NET / Java / Electron not required).
- **Pre-Configured Portable Folder**: Release archive ships with a ready-to-use `Z-Tag/` folder containing `desktop.ini` (Read-Only + Hidden + System) so the custom gold vinyl icon displays automatically in Windows Explorer upon extraction.
- **Native Windows 11/10 Explorer Integration**: Pure Rust COM shell extension adding a top-level right-click **Z-Tag** entry and hover InfoTip tooltips, installable/removable cleanly from Settings or via `--install-explorer` / `--uninstall-explorer`.
- **Single & Multi-File ID-Tag Editor**: Edit metadata across 24 audio formats with 1-click `×` tag removal, smart `<different>` value preservation across multi-track batches, automatic multi-value deduplication, and multiline support for comments and lyrics.
- **Smart Tag Priority & Unicode**: Prioritizes `ID3v2` over `APEv2` on MP3 files and writes Unicode `ID3v2` on WAV files (preserving accented characters and embedded cover art).
- **825-Style Instant Genre Autocomplete**: Prioritized worldwide catalog covering 15 primary genres, 107 everyday favorites, and 825 deduplicated styles (Electronic, Club, Hard Dance, Rock, Metal, Pop, French/Francophone, Oriental/World, Hip-Hop, Jazz, Classical, OST, Decades, and more) with accent-insensitive filtering from the first letter, cyan match highlighting, personal history priority, and `Tab` completion.
- **Fullscreen Multi-Source Cover Art Search**: Queries local album folder images, Apple Music (`1400×1400 PNG`), Deezer (`1000×1000 JPG`), MusicBrainz / Cover Art Archive (with `UPC` & `Catalog #` support), and square web covers in a clean fullscreen grid.
- **Offline TinyPNG-Grade PNG Optimizer**: Combines `imagequant` palette quantization, conditional edge-preserving 3×3 anti-grain denoising, and `oxipng` (`Libdeflater`) compression to deliver sharp `1400×1400` PNG covers around `150-170 KB`. Includes smart upscaling for small covers, `Ctrl+V` clipboard image/URL pasting, and optional `cover.png` saving to the album folder.
- **Batch File Renamer**: Default `%artist% - %title%` pattern with live preview, conflict detection, zero-padded track numbering (`01`, `02`, `03`), box-set disc helper (`CD1`, `CD2`, `CD3`), `AC/DC` slash protection, custom saved presets, and dynamic modifiers (`[TITLECASE]`, `[ASCII]`, `[STRIP]`, `[FIRSTVALUE]`).
- **Bilingual Fluent Dark UI**: Windows 11 Fluent-inspired dark interface in English (`EN`) and French (`FR`), animated blue progress indicator, and JSON export/import for settings and autocomplete history.
- **Polished Gold Vinyl Logo**: Finalized 1024×1024 vector-rendered logo and multi-size Windows icon (`16`-`256 px`).
