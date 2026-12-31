<p align="center"><img src="src/assets/logo.svg" width="88" alt=""></p>
<h1 align="center">Decant</h1>
<p align="center">Convert files, download videos, shrink them and edit PDFs.<br>One free Windows app that does the work on your own PC.</p>
<p align="center"><a href="../../releases/latest"><b>Download for Windows</b></a></p>

![Converting a list of files. Each one is a glass jar that fills as the work gets done.](docs/screenshots/convert.png)

## What it does

**Convert.** Drop in files or whole folders and pick what they should become.

| From | To |
|---|---|
| Photos: JPG, PNG, HEIC, WebP, AVIF, SVG, PSD, TIFF, JXL and more | JPG, PNG, WebP, AVIF, GIF, BMP, TIFF, ICO, PDF |
| Video: MP4, MKV, MOV, AVI, WebM, WMV, FLV and more | MP4, MKV, MOV, WebM, AVI, WMV, MPG, GIF, or just the sound |
| Audio: MP3, WAV, FLAC, M4A, OGG, WMA and more | MP3, M4A, WAV, FLAC, OGG, Opus, AAC, WMA, AIFF |
| Documents: DOCX, ODT, RTF, Markdown, HTML, EPUB, TXT and more | PDF, DOCX, ODT, RTF, HTML, Markdown, TXT, EPUB |
| Spreadsheets: XLSX, XLS, ODS, CSV, TSV, JSON | XLSX, CSV, TSV, JSON, HTML, PDF |
| PDF | DOCX, JPG, PNG, TXT, HTML, Markdown |
| PPTX, and subtitles (SRT, VTT, ASS) | Text formats, and each other |

**Download.** Paste one YouTube link or a whole list. Save as video up to 4K and beyond, MP3 or M4A, with subtitles if you want them. Playlists work, and so do most other video sites.

**Compress.** Say how big the video may be, such as 10 MB for Discord, and Decant works out the rest. Or choose by quality. It uses your graphics card when it can.

**Edit PDF.** Change the text that's already there. Add text, pictures, drawings, highlights and your signature. Fill in forms. Reorder, turn, add, remove and split pages. Add page numbers or a watermark. Black out private details so they're really gone, not just covered.

![Editing a PDF](docs/screenshots/pdf.png)

**Make it yours.** Five glass colours, any accent colour, light or dark, corner roundness, text size and spacing. Reorder the tools, or hide the ones you don't use.

![Appearance settings](docs/screenshots/settings.png)

## Good to know

- Your originals are never changed or overwritten. The one exception is pressing **Save** on a PDF you're editing; **Save a copy** leaves the first one alone.
- Files are never uploaded. Decant only goes online to look up and download videos, and to update the downloader when you ask.
- Windows may say the installer is from an unknown publisher, because it isn't signed. Choose **More info**, then **Run anyway**.
- If downloads stop working, a video site has probably changed. Press **Update** in Settings.
- PDF to Word keeps the text, not the exact layout. Old `.doc` and `.ppt` files need saving as `.docx` or `.pptx` first.
- Only download videos you have the right to keep, and follow the site's terms.

It needs 64-bit Windows 10 or 11.

## Build it yourself

You need [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 22 or newer, PowerShell 7, and the Visual Studio C++ build tools.

```powershell
npm install
npm run tools   # fetches FFmpeg, yt-dlp and the others, and checks their checksums
npm run dev     # runs the app
npm run dist    # builds the installer
```

`npm run check` checks the interface. `cargo test --lib` inside `src-tauri` tests the engine with real files. Add `-- --ignored` to include the test that downloads from YouTube.

The engine is Rust (`src-tauri/src`), the interface is Svelte (`src`), and [Tauri](https://tauri.app) joins them. The thinking behind the design is in [docs/DESIGN.md](docs/DESIGN.md).

Bug reports and pull requests are welcome.

## Licence

Decant is [MIT licensed](LICENSE). The programs it ships with have their own licences, listed in [THIRD_PARTY.md](THIRD_PARTY.md).
