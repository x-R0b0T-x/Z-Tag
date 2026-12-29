<div align="center">
  <img src="assets/ztag-logo-1024.png" alt="Z-Tag Logo" width="220" />
  <h1>Z-Tag</h1>
  <p><strong>Free, Fast &amp; Portable Audio Tag, Cover Art &amp; Batch Rename Editor for Windows 11 / 10</strong></p>
  <p><em>A standalone Rust + Tauri v2 desktop tool that plugs straight into the Windows Explorer right-click menu — zero installer, zero Electron bloat, zero external runtimes.</em></p>

  <p>
    <a href="https://github.com/x-R0b0T-x/Z-Tag/releases/latest"><img alt="Download Z-Tag v1.0 Portable ZIP" src="https://img.shields.io/badge/DOWNLOAD_v1.0-PORTABLE_WINDOWS-F59E0B?style=for-the-badge&logo=windows&logoColor=1B0D03&labelColor=0D0D14"></a>
    &nbsp;
    <a href="https://github.com/x-R0b0T-x/Z-Tag/stargazers"><img alt="GitHub Stars" src="https://img.shields.io/github/stars/x-R0b0T-x/Z-Tag?style=for-the-badge&logo=github&color=60CDFF&labelColor=0D0D14"></a>
  </p>

  <p>
    <img alt="Windows 11/10 x64" src="https://img.shields.io/badge/Platform-Windows_11%2F10_x64-0078D4?style=flat-square&logo=windows&logoColor=white">
    <img alt="Portable ~18.7 MB" src="https://img.shields.io/badge/Portable_EXE-~18.7_MB_(Zero_Installer)-F59E0B?style=flat-square&labelColor=14101C">
    <img alt="Rust + Tauri v2" src="https://img.shields.io/badge/Built_With-Rust_%2B_Tauri_v2-DEA584?style=flat-square&logo=rust&logoColor=white&labelColor=14101C">
    <img alt="24 Audio Formats" src="https://img.shields.io/badge/Formats-24_Audio_Extensions-34D399?style=flat-square&labelColor=14101C">
    <img alt="825 Music Styles" src="https://img.shields.io/badge/Genres-825_Styles_Autocomplete-60CDFF?style=flat-square&labelColor=14101C">
    <img alt="TinyPNG-Grade PNG" src="https://img.shields.io/badge/Cover_Art-1400×1400_PNG_Optimizer-B34DFF?style=flat-square&labelColor=14101C">
    <img alt="EN / FR" src="https://img.shields.io/badge/Languages-English_%7C_Français-00C2FF?style=flat-square&labelColor=14101C">
    <img alt="License GPL v3" src="https://img.shields.io/badge/License-GPL--3.0-B34DFF?style=flat-square&labelColor=14101C">
  </p>
</div>

---

## Screenshots

<div align="center">
  <table>
    <tr>
      <td align="center" width="50%">
        <img src="assets/screenshots/01-main-editor.png" alt="Z-Tag Multi-File ID-Tag Editor" width="100%" /><br />
        <sub><strong>Multi-File ID-Tag Editor &amp; Optimized 1400×1400 PNG Cover Art</strong></sub>
      </td>
      <td align="center" width="50%">
        <img src="assets/screenshots/02-genre-autocomplete.png" alt="Z-Tag 825-Style Instant Genre Autocomplete" width="100%" /><br />
        <sub><strong>825-Style Instant Genre Autocomplete (First-Letter Highlight)</strong></sub>
      </td>
    </tr>
    <tr>
      <td align="center" width="50%">
        <img src="assets/screenshots/04-batch-rename.png" alt="Z-Tag Smart Batch File Renamer" width="100%" /><br />
        <sub><strong>Smart Batch File Renamer &amp; Track / Disc Helper</strong></sub>
      </td>
      <td align="center" width="50%">
        <img src="assets/screenshots/05-french-settings.png" alt="Z-Tag French UI and Windows 11 Explorer Integration" width="100%" /><br />
        <sub><strong>French UI &amp; Windows 11 Explorer Integration</strong></sub>
      </td>
    </tr>
  </table>
  <br />
  <p>
    <img src="assets/screenshots/03-cover-search.png" alt="Z-Tag Fullscreen Multi-Source Cover Art Search" width="96%" /><br />
    <sub><strong>Fullscreen Multi-Source Cover Art Search</strong> — Local Folder, Apple Music, Deezer &amp; MusicBrainz / Cover Art Archive</sub>
  </p>
</div>

---

## Why Z-Tag?

Organizing a music library shouldn't require bloated installers, background services, or juggling three different apps just to clean tags, grab sharp album art, and rename tracks cleanly.

**Z-Tag** packs everything into one lightweight, portable Windows executable built in **Rust**:

- **True Single-File Portability**: Just extract the `Z-Tag` folder anywhere (SSD, HDD, USB drive) — it comes pre-configured with its custom gold vinyl folder icon (`desktop.ini`), requires **no installer**, and needs **zero `.NET`, Java, or Electron** runtime.
- **Native Windows 11 Explorer Integration**: Embeds a pure Rust COM shell extension that adds a **top-level right-click `Z-Tag` entry** and **hover InfoTip tooltips** right inside File Explorer. Enable or remove it in one click from Settings (or via `--install-explorer` / `--uninstall-explorer`).
- **Fast Single & Multi-File Tag Editing**:
  - Edit one track or an entire multi-disc album at once with smart `<different>` preservation (never accidentally overwrite unique titles or track numbers).
  - **1-click `×` tag removal** to instantly strip unwanted junk tags, URLs, or duplicate fields.
  - Automatic **multi-value deduplication** (e.g. `2026; 2026` → `2026`) and multiline inputs for comments & lyrics.
  - Prioritizes **`ID3v2` over `APEv2`** on MP3 and writes **Unicode `ID3v2`** on WAV files (full support for French accents and embedded cover art).
- **825-Style Instant Genre Autocomplete**:
  - Start typing the **very first letter** (e.g. `D` → *Dance, Deep House, Disco, Drill, Drum & Bass, Dub, Dubstep…*) and refine instantly.
  - **Accent-insensitive search** (`rai` → *Raï*, `electro` → *Électro*) with bold cyan match highlighting, personal history priority, and instant `Tab` completion.
  - Covers **15 primary genres**, **107 everyday favorites**, and **825 deduplicated styles** worldwide — Electronic, Club, Hard Dance, Techno, Trance, Rock, Metal, Pop, Hip-Hop, R&B, Jazz, Classical, French/Francophone (*Chanson Française, Variété Française, French Touch, Rap Français…*), Oriental & World (*Oriental, Raï, Chaâbi, Celtic, Bollywood, Afrobeats, Amapiano…*), OST, Anime, Video Game Music, and decades.
- **Fullscreen Multi-Source Cover Art Search**:
  - Direct native fullscreen grid querying **Local album folder covers**, **Apple Music (`1400×1400 PNG`)**, **Deezer (`1000×1000 JPG`)**, **MusicBrainz / Cover Art Archive** (including **`UPC`** & **`Catalog #`** lookup), and square web covers.
  - **Offline TinyPNG-Grade PNG Optimizer**: Built directly in Rust using `imagequant` palette quantization, conditional edge-preserving 3×3 anti-grain denoising, and `oxipng` (`Libdeflater`) compression — delivering razor-sharp `1400×1400` PNG covers at **~150–170 KB**.
  - Keeps crisp native resolution (`≤ 1400px`) by default, with one-click **Upscale to `1400×1400`** for small covers.
  - **`Ctrl+V` clipboard paste** (paste a raw image or direct `http(s)://` image URL straight onto the editor) and optional **`cover.png` saving** inside the album folder.
- **Smart Batch File Renamer**:
  - Clean default pattern `%artist% - %title%` so Windows Explorer sorts cleanly by track number (`01`, `02`, `03`) and box-set disc (`CD1`, `CD2`, `CD3`).
  - Live before/after preview with conflict detection, **`AC/DC` slash protection**, custom saved presets, and dynamic modifiers: `[TITLECASE]...[]`, `[ASCII]...[]`, `[STRIP]chars,text[]`, `[FIRSTVALUE]a,b[]`.
- **Bilingual Fluent Dark UI (EN / FR)**:
  - Sleek Windows 11 Fluent dark interface with instant **English ↔ French** switching (translating every label, button, tooltip, and `<different>` / `<différent>` placeholder).
  - Smooth animated blue progress bar during loading, cover fetching, optimization, and saving.
  - **Export / Import** all preferences and autocomplete history as JSON (`ztag-settings.json`).

---

## Supported Audio Formats (24 Extensions)

| Category | Formats |
| :--- | :--- |
| **Lossless** | `FLAC`, `WAV`, `AIFF`, `AIF`, `AIFC`, `ALAC`, `APE`, `WV` (WavPack), `TTA`, `DSF` (DSD) |
| **Lossy** | `MP3`, `M4A`, `MP4`, `M4B`, `AAC`, `OGG`, `OGA`, `OPUS`, `SPX` (Speex), `MPC` (Musepack), `WMA` |
| **Containers** | `MKA` (Matroska Audio), `ASF`, `WEBM` |

---

## Portable Installation (Windows 11 / 10)

1. Download **`Z-Tag.v1.0.zip`** from the [Latest Release](https://github.com/x-R0b0T-x/Z-Tag/releases/latest).
2. Extract the archive anywhere you like — you will immediately get the **`Z-Tag`** folder with its custom gold vinyl icon and **`Z-Tag.exe`** inside.
3. Run **`Z-Tag.exe`** — drag & drop audio files or folders onto the window, or open **Settings (⚙)** to enable the **Windows Explorer right-click menu** and **hover InfoTip tooltips**.

> **CLI Explorer Controls**
> ```powershell
> .\Z-Tag.exe --install-explorer    # Register right-click menu & InfoTip tooltips
> .\Z-Tag.exe --uninstall-explorer  # Cleanly remove Explorer integration
> ```

> **Windows SmartScreen Note**: Because `Z-Tag.exe` is an independent open-source build and is **not digitally code-signed**, Windows SmartScreen may show an *"Unknown publisher"* warning on first launch. You can verify the file integrity with the SHA-256 checksum provided on the release page, then click **More info → Run anyway**.

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + Enter` | Save changes & close |
| `Ctrl + V` | Paste cover art image or image URL from clipboard |
| `Tab` | Accept top autocomplete suggestion (Genre / Artist / Label) |
| `↑` / `↓` + `Enter` | Navigate & select autocomplete suggestion |
| `Esc` | Close active popup / modal / fullscreen cover search |

---

## Tech Stack & Building from Source

- **Core & Metadata**: Rust (`lofty` 0.22, `walkdir`, `serde`, `tokio`)
- **Cover Optimizer**: `image` 0.25, `imagequant` 4.4, `png` 0.17, `oxipng` 9.1 (`Libdeflater`)
- **Windows Shell Extension**: Pure Rust COM DLL (`IExplorerCommand` + `IQueryInfo`/`IPersistFile`) via `windows` / `windows-core`
- **Desktop Shell & UI**: Tauri v2 + TypeScript + Vite (zero UI framework bloat)

**Prerequisites**: Rust (`cargo`), Node.js (v18+), and Windows 10/11 SDK.

```bash
npm install
cargo test --release -p ztag-core
npm run build
npx tauri build --no-bundle
```

The standalone executable is output to `target\release\z-tag.exe`.

---

## License

Licensed under the **GNU General Public License v3.0 (GPL-3.0)** — see [LICENSE](LICENSE) for details.

---

<div align="center">
  <sub>
    #ZTag #AudioTagger #TagEditor #ID3TagEditor #MusicTagger #MetadataEditor #FLAC #MP3Tagger #CoverArt #AlbumArt #BatchRenamer #Windows11 #ExplorerIntegration #ContextMenu #Portable #Rust #Tauri #AudioMetadata #MusicLibrary #MusicOrganizer #OpenSource
  </sub>
</div>
