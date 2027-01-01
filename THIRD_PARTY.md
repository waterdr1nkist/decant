# Third-party software

Decant's own code is under the MIT licence (see `LICENSE`). It ships with the programs below, unchanged, and runs them as separate programs. Each keeps its own licence.

| Program | Used for | Licence | Source code |
|---|---|---|---|
| FFmpeg 9.1 (essentials build by gyan.dev) | Video, audio, compressing | GPL-3.0 | [FFmpeg](https://github.com/FFmpeg/FFmpeg/tree/n9.1), [build](https://github.com/GyanD/codexffmpeg/releases/tag/9.1) |
| pandoc 3.15 | Documents | GPL-2.0-or-later | [pandoc](https://github.com/jgm/pandoc/tree/3.15) |
| yt-dlp 2026.12.12 | Downloading videos | Unlicense; the packaged `.exe` as a whole is GPL-3.0-or-later | [yt-dlp](https://github.com/yt-dlp/yt-dlp/tree/2026.12.12) |
| Deno 2.9.10 | Runs scripts yt-dlp needs | MIT | [deno](https://github.com/denoland/deno/tree/v2.9.10) |
| PDFium 8179 (build by bblanchon) | Showing and editing PDFs | BSD-3-Clause and Apache-2.0 | [PDFium](https://pdfium.googlesource.com/pdfium/+/refs/heads/chromium/8179), [build](https://github.com/bblanchon/pdfium-binaries/releases/tag/chromium%2F8179) |
| qpdf 12.4.4 | Passwords on PDFs, making them smaller | Apache-2.0 | [qpdf](https://github.com/qpdf/qpdf/tree/v12.4.4) |
| whisper.cpp 1.9.2 | Turning speech into subtitles | MIT | [whisper.cpp](https://github.com/ggml-org/whisper.cpp/tree/v1.9.2) |

The Microsoft Visual C++ runtime files that qpdf and whisper.cpp need come from qpdf's own release.

Decant's screen recorder (`src-tauri/src/record`) is built on code from [Crust](https://github.com/kleo6647/Crust) by kleo6647, changed to fit. It's under the MIT licence, and its notice is in `scripts/notices/crust.txt` and in the installed `licenses` folder.

The background remover isn't included either. The first time you ask for it, Decant downloads a small U²-Net model called silueta (Apache-2.0, from [U-2-Net](https://github.com/xuebinqin/U-2-Net)), as published by [rembg](https://github.com/danielgatis/rembg) (MIT), and checks that it's the right file. Windows' own machine learning runs it.

The AI vocal remover isn't included. If you choose it, Decant downloads a model called UVR-MDX-NET-Inst_HQ_4, made by the developers of [Ultimate Vocal Remover](https://github.com/Anjok07/ultimatevocalremovergui) (Anjok07 and aufr33), who let other apps use their models under the MIT licence with credit. It's an [MDX-Net](https://github.com/kuielab/mdx-net) (MIT, KUIELab and Woosung Choi), as published by [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx). Decant checks that it's the right file, and Windows' own machine learning runs it. Decant isn't made or endorsed by any of them.

Speech models aren't included. The first time you make subtitles, Decant downloads the one you chose, converted from OpenAI's Whisper (MIT), from [Hugging Face](https://huggingface.co/ggerganov/whisper.cpp).

Faster captions aren't included. If you install them, Decant downloads the same [whisper.cpp](https://github.com/ggml-org/whisper.cpp/tree/v1.9.2) 1.9.2 (MIT) again, with the part that uses the graphics card through Vulkan. whisper.cpp doesn't publish that part for Windows, so it comes from release [b10261](https://github.com/ggml-org/llama.cpp/releases/tag/b10261) of llama.cpp (MIT), by the same developers, which was built from exactly the same ggml source.

The face finder isn't included. If you ask for it, Decant downloads [YuNet](https://github.com/opencv/opencv_zoo/tree/main/models/face_detection_yunet) (MIT, Shiqi Yu) from OpenCV's model zoo. Windows' own machine learning runs it, or the Modern AI Runtime where Windows is too old for it.

The speech finder isn't included. If you choose it, Decant downloads [Silero VAD](https://github.com/snakers4/silero-vad) 5.1.2 (MIT, Silero Team), and the Modern AI Runtime, which runs it.

The AI voice cleaner isn't included. If you choose it, Decant downloads the `deep-filter` tool of [DeepFilterNet](https://github.com/Rikorose/DeepFilterNet) 0.5.6 (MIT or Apache-2.0, Hendrik Schröter), with the DeepFilterNet3 model inside it, and runs it as a program of its own.

Decant checks that each of these is the right file, and isn't made or endorsed by any of their makers.

The Modern AI Runtime add-on isn't included. If you install it, or something that needs it, Decant downloads [ONNX Runtime](https://github.com/microsoft/onnxruntime) 1.24.4 (MIT, Microsoft) with DirectML support, from Microsoft's [NuGet package](https://www.nuget.org/packages/Microsoft.ML.OnnxRuntime.DirectML/1.24.4), and checks that it's the right file. It uses the DirectML that comes with Windows.

Each add-on's licence is saved with it: in `addons\licenses` in Decant's data folder, or in `licenses` in the folder you chose.

The Discord and WhatsApp marks are from [Simple Icons](https://github.com/simple-icons/simple-icons) (CC0). They're trademarks of their owners and only name where a file is going.

The `licenses` folder next to the installed app holds the full text of the GPL, the licences of qpdf, whisper.cpp and Crust, PDFium's notices, and the licence of every library compiled into Decant, including the Familjen Grotesk font (SIL Open Font License) and the Lucide icons (ISC).

PDFs made from documents are printed by the copy of Microsoft Edge that comes with Windows. Decant doesn't include it.
