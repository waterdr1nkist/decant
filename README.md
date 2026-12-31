<p align="center"><img src="src/assets/logo.svg" width="88" alt=""></p>
<h1 align="center">Decant</h1>
<p align="center">Convert files, download and cut videos, shrink things and edit PDFs.<br>One free Windows app that does the work on your own PC.</p>
<p align="center"><a href="../../releases/latest"><b>Download for Windows</b></a></p>

![Converting a list of files. Each one is a glass jar that fills as the work gets done.](docs/screenshots/convert.png)

## What it does

**Convert.** Drop in files or whole folders and pick what they should become.

| From | To |
|---|---|
| Photos: JPG, PNG, HEIC, WebP, AVIF, SVG, PSD, TIFF, JXL and more | JPG, PNG, WebP, AVIF, GIF, BMP, TIFF, ICO, PDF, or the text in them |
| Video: MP4, MKV, MOV, AVI, WebM, WMV, FLV and more | MP4, MKV, MOV, WebM, AVI, WMV, MPG, GIF, just the sound, or subtitles |
| Audio: MP3, WAV, FLAC, M4A, OGG, WMA and more | MP3, M4A, WAV, FLAC, OGG, Opus, AAC, WMA, AIFF, or subtitles |
| Documents: DOCX, ODT, RTF, Markdown, HTML, EPUB, TXT and more | PDF, DOCX, ODT, RTF, HTML, Markdown, TXT, EPUB |
| Spreadsheets: XLSX, XLS, ODS, CSV, TSV, JSON | XLSX, CSV, TSV, JSON, HTML, PDF |
| PDF | DOCX, JPG, PNG, TXT, HTML, Markdown |
| PPTX, and subtitles (SRT, VTT, ASS) | Text formats, and each other |

A batch of photos can go into one PDF. Subtitles are written by listening to the speech, on your own PC.

**Download.** Paste one YouTube link or a whole list. Save as video up to 4K and beyond, MP3 or M4A, with subtitles if you want them, or only the part between two times. Playlists work, and so do most other video sites.

**Compress.** Videos, photos and PDFs. Say how big the file may be, such as 20 MB for Discord, and Decant works out the rest. Or choose by quality, and save the settings you like as presets.

**Edit video.** Drag two handles to keep only the part you want. Crop it, or join several clips into one.

![Trimming and cropping a video](docs/screenshots/video.png)

**Edit PDF.** Change the text that's already there. Add text, pictures, drawings, highlights and your signature. Fill in forms. Reorder, turn, add, remove and split pages. Add page numbers or a watermark. Black out private details so they're really gone, not just covered. Add or remove a password, and make scanned pages searchable.

![Editing a PDF](docs/screenshots/pdf.png)

**By itself.** Right-click a file in Windows to convert, compress or edit it (on Windows 11, under **Show more options**). Watch a folder, and anything put in it is handled for you. Copy a YouTube link, and Decant offers to download it. The last two are off until you switch them on.

**Make it yours.** Twelve themes and two made for OLED screens, any accent colour, light, slate, dark or pure black, see-through or solid bars, corner roundness, text size and spacing, and soft click sounds if you like them. Reorder the tools, or hide the ones you don't use.

![Appearance settings](docs/screenshots/settings.png)

## Good to know

- Your originals are never changed or overwritten. The one exception is pressing **Save** on a PDF you're editing; **Save a copy** leaves the first one alone.
- Files are never uploaded. Decant goes online to look up and download videos, to see if there's a new version of itself (you can turn that off), to fetch updates when you ask, and to fetch a speech model from Hugging Face the first time you make subtitles.
- Windows may say the installer is from an unknown publisher, because it isn't signed. Choose **More info**, then **Run anyway**.
- If downloads stop working, a video site has probably changed. Press **Update** in Settings.
- Subtitles and text read from pictures can contain mistakes, so check them. Reading pictures uses the languages set up in Windows.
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

`npm run check` checks the interface. `cargo test --lib` inside `src-tauri` tests the engine with real files. Add `-- --ignored` for the tests that use the internet or the clipboard.

The engine is Rust (`src-tauri/src`), the interface is Svelte (`src`), and [Tauri](https://tauri.app) joins them. The thinking behind the design is in [docs/DESIGN.md](docs/DESIGN.md).

Bug reports and pull requests are welcome.

## Licence

Decant is [MIT licensed](LICENSE). The programs it ships with have their own licences, listed in [THIRD_PARTY.md](THIRD_PARTY.md).
