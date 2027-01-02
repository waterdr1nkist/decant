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

The high-detail background remover isn't included. If you choose **High detail**, Decant downloads IS-Net's general-use model, from [DIS](https://github.com/xuebinqin/DIS) (Apache-2.0, Xuebin Qin and others), as published by [rembg](https://github.com/danielgatis/rembg) (MIT) in the ONNX form, and the Modern AI Runtime, which runs it.

Offline OCR isn't included. If you install it, Decant downloads three small models of [PaddleOCR](https://github.com/PaddlePaddle/PaddleOCR) (Apache-2.0, PaddlePaddle Authors): PP-OCRv4's text finder and reader, and the one that tells which way up a line is. They come in the ONNX form from [RapidOCR](https://github.com/RapidAI/RapidOCR) (Apache-2.0), from its author's page on [Hugging Face](https://huggingface.co/SWHL/RapidOCR), and the list of characters comes from PaddleOCR itself. The Modern AI Runtime runs them.

The AI vocal remover isn't included. If you choose it, Decant downloads a model called UVR-MDX-NET-Inst_HQ_4, made by the developers of [Ultimate Vocal Remover](https://github.com/Anjok07/ultimatevocalremovergui) (Anjok07 and aufr33), who let other apps use their models under the MIT licence with credit. It's an [MDX-Net](https://github.com/kuielab/mdx-net) (MIT, KUIELab and Woosung Choi), as published by [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx). Decant checks that it's the right file, and Windows' own machine learning runs it. Decant isn't made or endorsed by any of them.

Speech models aren't included. The first time you make subtitles, Decant downloads the one you chose, converted from OpenAI's Whisper (MIT), from [Hugging Face](https://huggingface.co/ggerganov/whisper.cpp).

Faster captions aren't included. If you install them, Decant downloads the same [whisper.cpp](https://github.com/ggml-org/whisper.cpp/tree/v1.9.2) 1.9.2 (MIT) again, with the part that uses the graphics card through Vulkan. whisper.cpp doesn't publish that part for Windows, so it comes from release [b10261](https://github.com/ggml-org/llama.cpp/releases/tag/b10261) of llama.cpp (MIT), by the same developers, which was built from exactly the same ggml source.

The face finder isn't included. If you ask for it, Decant downloads [YuNet](https://github.com/opencv/opencv_zoo/tree/main/models/face_detection_yunet) (MIT, Shiqi Yu) from OpenCV's model zoo. Windows' own machine learning runs it, or the Modern AI Runtime where Windows is too old for it.

The speech finder isn't included. If you choose it, Decant downloads [Silero VAD](https://github.com/snakers4/silero-vad) 5.1.2 (MIT, Silero Team), and the Modern AI Runtime, which runs it.

The AI voice cleaner isn't included. If you choose it, Decant downloads the `deep-filter` tool of [DeepFilterNet](https://github.com/Rikorose/DeepFilterNet) 0.5.6 (MIT or Apache-2.0, Hendrik Schröter), with the DeepFilterNet3 model inside it, and runs it as a program of its own.

The AI upscaler isn't included. If you choose it, Decant downloads the Windows tool of [Real-ESRGAN](https://github.com/xinntao/Real-ESRGAN/releases/tag/v0.2.5.0) from its own release page, and runs it as a program of its own. The tool is [Real-ESRGAN-ncnn-vulkan](https://github.com/xinntao/Real-ESRGAN-ncnn-vulkan) (MIT, Xintao Wang), based on [realsr-ncnn-vulkan](https://github.com/nihui/realsr-ncnn-vulkan) (MIT, nihui). The models with it, realesrgan-x4plus and realesr-animevideov3, belong to Real-ESRGAN (BSD-3-Clause, Xintao Wang).

Smooth slow motion isn't included. If you choose it, Decant downloads [rife-ncnn-vulkan](https://github.com/nihui/rife-ncnn-vulkan/releases/tag/20221029) (MIT, nihui) from its own release page, and runs it as a program of its own. Only one of its models is kept: RIFE 4.6, from [Practical-RIFE](https://github.com/hzwer/Practical-RIFE) (MIT, hzwer), which goes on from [ECCV2022-RIFE](https://github.com/hzwer/ECCV2022-RIFE) (MIT, Megvii).

Both tools have [ncnn](https://github.com/Tencent/ncnn) (BSD-3-Clause, Tencent), [glslang](https://github.com/KhronosGroup/glslang) (BSD-3-Clause and others, Khronos Group and others) and [libwebp](https://chromium.googlesource.com/webm/libwebp) (BSD-3-Clause, Google) inside them, and come with Microsoft's `vcomp140.dll`, which Visual C++ programs may pass on.

The magic eraser isn't included. If you choose it, Decant downloads [LaMa](https://github.com/advimman/lama) (Apache-2.0, Roman Suvorov and others, Samsung Research), converted to ONNX by [Carve](https://huggingface.co/Carve/LaMa-ONNX) (Apache-2.0), and the Modern AI Runtime, which runs it.

The translators aren't included. If you choose one, Decant downloads [OPUS-MT](https://github.com/Helsinki-NLP/Opus-MT) from English to Spanish, French or German, made by the Language Technology Research Group at the University of Helsinki (Jörg Tiedemann and others) from the [OPUS](https://opus.nlpl.eu/) collection. The [Spanish](https://huggingface.co/onnx-community/opus-mt-en-es), [French](https://huggingface.co/onnx-community/opus-mt-en-fr) and [German](https://huggingface.co/onnx-community/opus-mt-en-de) ones were converted to ONNX and made smaller by the ONNX Community, and are shared under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The Modern AI Runtime runs them.

The AI narrator isn't included. If you choose it, Decant downloads [Kokoro-82M](https://huggingface.co/hexgrad/Kokoro-82M) (Apache-2.0, hexgrad), converted to ONNX by the [ONNX Community](https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX), nine of its voices, and the English pronunciation dictionaries of [Misaki](https://github.com/hexgrad/misaki) (Apache-2.0, hexgrad). The Modern AI Runtime runs it. Decant works out how words are said with those dictionaries and rules of its own (`src-tauri/src/phones.rs`), so no eSpeak NG or other GPL code is in it or downloaded by it.

Decant checks that each of these is the right file, and isn't made or endorsed by any of their makers.

The film colours in Edit video and the styles in Settings → Add-ons, with their drawings, icons and sounds, were made for Decant, and are yours to use under [CC0](https://creativecommons.org/publicdomain/zero/1.0/).

The Modern AI Runtime add-on isn't included. If you install it, or something that needs it, Decant downloads [ONNX Runtime](https://github.com/microsoft/onnxruntime) 1.24.4 (MIT, Microsoft) with DirectML support, from Microsoft's [NuGet package](https://www.nuget.org/packages/Microsoft.ML.OnnxRuntime.DirectML/1.24.4), and checks that it's the right file. It uses the DirectML that comes with Windows.

Each add-on's licence is saved with it: in `addons\licenses` in Decant's data folder, or in `licenses` in the folder you chose.

Sending to devices nearby and receiving from them follows version 2 of the open [LocalSend protocol](https://github.com/localsend/protocol). It's Decant's own code, and nothing of the [LocalSend](https://github.com/localsend/localsend) app (Apache-2.0) is in it. Decant isn't made or endorsed by LocalSend's makers. These libraries are compiled in for it:

| Library | Used for | Licence |
|---|---|---|
| [rustls](https://github.com/rustls/rustls) 0.23 | Encrypted connections | Apache-2.0, ISC or MIT |
| [ring](https://github.com/briansmith/ring) 0.17 | The cryptography under it | Apache-2.0 and ISC |
| [rcgen](https://github.com/rustls/rcgen) 0.14 | The certificate this PC is recognised by, made anew each time Decant starts | MIT or Apache-2.0 |
| [httparse](https://github.com/seanmonstar/httparse) 1 | Reading what other devices ask | MIT or Apache-2.0 |
| [socket2](https://github.com/rust-lang/socket2) 0.6 | Finding devices on the network | MIT or Apache-2.0 |

The Discord and WhatsApp marks are from [Simple Icons](https://github.com/simple-icons/simple-icons) (CC0). They're trademarks of their owners and only name where a file is going.

The `licenses` folder next to the installed app holds the full text of the GPL, the licences of qpdf, whisper.cpp and Crust, PDFium's notices, and the licence of every library compiled into Decant, including the Familjen Grotesk font (SIL Open Font License) and the Lucide icons (ISC).

PDFs made from documents are printed by the copy of Microsoft Edge that comes with Windows. Decant doesn't include it.
