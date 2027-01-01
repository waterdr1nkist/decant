//! Add-ons: models and runtimes that not everybody needs, fetched when they're asked for. What there is to get is one list, `ADDONS`.
//! Everything else here works from it: fetching, checking, repairing, removing and moving.
//!
//! The first four are older than this list and have folders of their own in Decant's folder (`speech`, `vocals`, `photos`). They're found
//! there as they always were, by this Decant and by older ones. Anything newer goes in `addons`, and all of it in one folder once somebody picks one.

use crate::net::{self, Want};
use crate::proc::{plain, Ctx, Res};
use crate::{erase, ort, photos, rename::patient, stems};
use serde::Serialize;
use std::any::Any;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock, RwLock, TryLockError};

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
#[allow(dead_code)] // the tabs are there before everything in them is
pub enum Category { Audio, Video, Photo, Pdf, Workflow, Looks }

/// One file that's taken out of an archive: where it is in there, and what it's called afterwards.
pub struct Extract { pub from: &'static str, pub to: &'static str, pub size: u64, pub sha256: &'static str }
/// One download. It's kept as it is, or only what `extract` lists is, if it's an archive.
pub struct Artifact { pub url: &'static str, pub file: &'static str, pub size: u64, pub sha256: &'static str, pub extract: &'static [Extract] }
pub struct AddonSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
    pub category: Category,
    /// The tools it's for, by the names they have in the sidebar.
    pub used_by: &'static [&'static str],
    /// Where its files go, inside the add-ons folder.
    pub folder: &'static str,
    /// From before there was a list: without a folder of somebody's choosing, `folder` is right in Decant's own.
    pub early: bool,
    pub artifacts: &'static [Artifact],
    /// Others that have to be there for it to work. They're fetched along with it.
    pub requires: &'static [&'static str],
    pub license: &'static str,
    pub license_url: &'static str,
    /// Goes in the `licenses` folder beside it.
    pub notice: &'static str,
    /// Quicker on a graphics card.
    pub prefers_gpu: bool,
    /// Goes up whenever its files change.
    pub version: u32,
    /// What the jar says while it's fetched.
    pub label: &'static str,
    /// Only there for others, and of no use once they're gone.
    pub shared: bool,
}

/// Every sum here was worked out from, or compared with, what the address really sends. Never add one that wasn't: leave the add-on out instead.
pub const ADDONS: &[AddonSpec] = &[
    AddonSpec {
        id: "whisper-fast", name: "Speech model (fast)", summary: "Writes captions and transcripts quickly. Best for clear speech.", category: Category::Audio,
        used_by: &["Convert", "Edit video", "Edit audio"], folder: "speech", early: true, requires: &[],
        artifacts: &[Artifact {
            url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base-q5_1.bin", file: "ggml-base-q5_1.bin",
            size: 59_707_625, sha256: "422f1ae452ade6f30a004d7e5c6a43195e4433bc370bf23fac9cc591f01a8898", extract: &[],
        }],
        license: "MIT", license_url: "https://github.com/openai/whisper/blob/main/LICENSE", notice: include_str!("../notices/whisper.txt"),
        prefers_gpu: false, version: 1, label: "Downloading the speech model (one time)", shared: false,
    },
    AddonSpec {
        id: "whisper-accurate", name: "Speech model (accurate)", summary: "Writes captions and transcripts with fewer mistakes, even with accents or background noise. Takes longer.", category: Category::Audio,
        used_by: &["Convert", "Edit video", "Edit audio"], folder: "speech", early: true, requires: &[],
        artifacts: &[Artifact {
            url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q5_0.bin", file: "ggml-large-v3-turbo-q5_0.bin",
            size: 574_041_195, sha256: "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2", extract: &[],
        }],
        license: "MIT", license_url: "https://github.com/openai/whisper/blob/main/LICENSE", notice: include_str!("../notices/whisper.txt"),
        prefers_gpu: false, version: 1, label: "Downloading the speech model (one time)", shared: false,
    },
    AddonSpec {
        id: "vocals-ai", name: "AI vocal remover", summary: "Separates vocals from music far better than the basic method, and works on mono audio too.", category: Category::Audio,
        used_by: &["Edit audio", "Edit video"], folder: "vocals", early: true, requires: &[],
        artifacts: &[Artifact {
            url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/source-separation-models/UVR-MDX-NET-Inst_HQ_4.onnx", file: "UVR-MDX-NET-Inst_HQ_4.onnx",
            size: 59_074_650, sha256: "af6de857b80f3ea7c4fd7b0380e7138f5ecf91da3e5f140c463b5aa6d927636f", extract: &[],
        }],
        license: "MIT", license_url: "https://github.com/Anjok07/ultimatevocalremovergui#license", notice: include_str!("../notices/vocals.txt"),
        prefers_gpu: true, version: 1, label: "Downloading the AI vocal remover (one time)", shared: false,
    },
    AddonSpec {
        id: "bg-remover", name: "Background remover", summary: "Finds the subject of a photo, so you can blur, recolour or clear what’s behind it.", category: Category::Photo,
        used_by: &["Edit photos"], folder: "photos", early: true, requires: &[],
        artifacts: &[Artifact {
            url: "https://github.com/danielgatis/rembg/releases/download/v0.0.0/silueta.onnx", file: "silueta.onnx",
            size: 44_173_029, sha256: "75da6c8d2f8096ec743d071951be73b4a8bc7b3e51d9a6625d63644f90ffeedb", extract: &[],
        }],
        license: "Apache-2.0", license_url: "https://github.com/xuebinqin/U-2-Net/blob/master/LICENSE", notice: include_str!("../notices/silueta.txt"),
        prefers_gpu: true, version: 1, label: "Downloading the background remover (one time)", shared: false,
    },
    // whisper.cpp has never published a build for Windows that uses Vulkan, but its ggml looks for other parts beside it when it starts. So this is
    // whisper.cpp 1.9.2 as it's published, with the Vulkan part from its sister project. Release b10261 of llama.cpp was built from exactly the
    // same ggml: the git trees of ggml/src (470d13ba) and ggml/include (9b4706c9) are the same in both. Never raise one without the other.
    AddonSpec {
        id: "whisper-vulkan", name: "Faster captions (graphics card)", summary: "Writes captions and transcripts on your graphics card, many times faster than the processor. The first time takes a little longer.", category: Category::Video,
        used_by: &["Convert", "Edit video", "Edit audio"], folder: "whisper-vulkan", early: false, requires: &[],
        artifacts: &[
            Artifact {
                url: "https://github.com/ggml-org/whisper.cpp/releases/download/v1.9.2/whisper-bin-x64.zip", file: "whisper-bin-x64.zip",
                size: 8_194_445, sha256: "49dcc16de826f20bd53d44f947a1ae49dfa81f86cad67a64d80820cb192d674a",
                extract: &[
                    Extract { from: "Release/whisper-cli.exe", to: "whisper-cli.exe", size: 479_232, sha256: "95e3c0b0e778ad9499eb0125f97c1dcf437dd9eb4ea77050b043574f93c2631d" },
                    Extract { from: "Release/whisper.dll", to: "whisper.dll", size: 1_368_064, sha256: "792fc523c7ad16e6b9c348e30ad5e5f591165cbcf6a80ca8d0db02a38ce3eea2" },
                    Extract { from: "Release/ggml.dll", to: "ggml.dll", size: 67_584, sha256: "894c6237ee7849843213906a2b6a0b371aaa6234048d465f206d910ae846fafb" },
                    Extract { from: "Release/ggml-base.dll", to: "ggml-base.dll", size: 666_624, sha256: "1482359d921b4c1b183d49db1d770f9b5e90d86a618b8b648d4845c2471ad6b0" },
                    Extract { from: "Release/ggml-cpu-x64.dll", to: "ggml-cpu-x64.dll", size: 794_112, sha256: "af0f1c2f28ff9e3f472481dd969907bda85fa39d4fde17617d4bb0b389301b60" },
                    Extract { from: "Release/ggml-cpu-sse42.dll", to: "ggml-cpu-sse42.dll", size: 790_016, sha256: "7318a9a3b95a85b2453c437b274412bbbae89e5ecdf5babb19b99edc06ded063" },
                    Extract { from: "Release/ggml-cpu-sandybridge.dll", to: "ggml-cpu-sandybridge.dll", size: 803_328, sha256: "ee47db7dc40fb30eca73e62a05306059c2c3c42aecddf2e8d6ad7e530069b815" },
                    Extract { from: "Release/ggml-cpu-haswell.dll", to: "ggml-cpu-haswell.dll", size: 811_008, sha256: "f8cf2f35a06498d783d77fde42004dd54d2f8236b0d42ac323b94bba65a603c4" },
                    Extract { from: "Release/ggml-cpu-skylakex.dll", to: "ggml-cpu-skylakex.dll", size: 852_992, sha256: "164e2793897944a43ee071ce6c0b09018088bdf4dd8b14ac0755c58849cf8c50" },
                    Extract { from: "Release/ggml-cpu-cannonlake.dll", to: "ggml-cpu-cannonlake.dll", size: 853_504, sha256: "2ef36f05fa252ff4fdcb8d42ebce1ceba4f3d3de12b93bed15bdee6237dccd63" },
                    Extract { from: "Release/ggml-cpu-cascadelake.dll", to: "ggml-cpu-cascadelake.dll", size: 850_944, sha256: "505899aaf3f99c5d714361640f561458ea97f8a09eb0614568a66bead2115cb0" },
                    Extract { from: "Release/ggml-cpu-icelake.dll", to: "ggml-cpu-icelake.dll", size: 850_944, sha256: "78ad143ee2e674d037b4840ef33b5748a0659762a26e0ae2b621c4f9451cbde8" },
                    Extract { from: "Release/ggml-cpu-alderlake.dll", to: "ggml-cpu-alderlake.dll", size: 809_984, sha256: "d1c5411561361f7ce71ff8455ecf01f666f581b0608fa91a1dfe7d3fd6a25bd1" },
                ],
            },
            Artifact {
                url: "https://github.com/ggml-org/llama.cpp/releases/download/b10261/llama-b10261-bin-win-vulkan-x64.zip", file: "llama-b10261-bin-win-vulkan-x64.zip",
                size: 34_126_589, sha256: "18acca09fc5607253d825b640d5d4c4b9a6f01679774a4ef29df7d889820f165",
                extract: &[Extract { from: "ggml-vulkan.dll", to: "ggml-vulkan.dll", size: 52_332_032, sha256: "dbfa155884848ad59a77d77fc176c2cf194f9063393bb0c94b6b371ed02709a9" }],
            },
        ],
        license: "MIT", license_url: "https://github.com/ggml-org/whisper.cpp/blob/master/LICENSE", notice: include_str!("../notices/whisper-vulkan.txt"),
        prefers_gpu: true, version: 1, label: "Downloading faster captions (one time)", shared: false,
    },
    // The address names the commit, so what's there can't change. Its sum is also the name the file has in the repository's own large file storage.
    AddonSpec {
        id: "privacy-blur", name: "Face finder", summary: "Finds faces in a photo, so you can blur them with one click.", category: Category::Photo,
        used_by: &["Edit photos"], folder: "privacy-blur", early: false, requires: &[],
        artifacts: &[Artifact {
            url: "https://github.com/opencv/opencv_zoo/raw/f12e12798e8314f7c074a6656816c048dcc95b7a/models/face_detection_yunet/face_detection_yunet_2023mar.onnx", file: "face_detection_yunet_2023mar.onnx",
            size: 232_589, sha256: "8f2383e4dd3cfbb4553ea8718107fc0423210dc964f9f4280604804ed2552fa4", extract: &[],
        }],
        license: "MIT", license_url: "https://github.com/opencv/opencv_zoo/blob/main/models/face_detection_yunet/LICENSE", notice: include_str!("../notices/yunet.txt"),
        prefers_gpu: false, version: 1, label: "Downloading the face finder (one time)", shared: false,
    },
    AddonSpec {
        id: "silero-vad", name: "Speech finder", summary: "Tells speech from music, games and noise, so the dead air between can be cut out.", category: Category::Audio,
        used_by: &["Edit video", "Edit audio"], folder: "silero-vad", early: false, requires: &["onnx-directml"],
        artifacts: &[Artifact {
            url: "https://github.com/snakers4/silero-vad/raw/v5.1.2/src/silero_vad/data/silero_vad.onnx", file: "silero_vad.onnx",
            size: 2_327_524, sha256: "2623a2953f6ff3d2c1e61740c6cdb7168133479b267dfef114a4a3cc5bdd788f", extract: &[],
        }],
        license: "MIT", license_url: "https://github.com/snakers4/silero-vad/blob/master/LICENSE", notice: include_str!("../notices/silero.txt"),
        prefers_gpu: false, version: 1, label: "Downloading the speech finder (one time)", shared: false,
    },
    // A program of its own with DeepFilterNet3 inside. Decant runs it, and isn't linked with it.
    AddonSpec {
        id: "voice-denoise", name: "AI voice cleaner", summary: "Takes fans, hiss, traffic and keyboards out from behind a voice, far better than the basic method.", category: Category::Audio,
        used_by: &["Edit video", "Edit audio"], folder: "voice-denoise", early: false, requires: &[],
        artifacts: &[Artifact {
            url: "https://github.com/Rikorose/DeepFilterNet/releases/download/v0.5.6/deep-filter-0.5.6-x86_64-pc-windows-msvc.exe", file: "deep-filter.exe",
            size: 26_912_256, sha256: "75e11fa16445f560cb6b021521ddb89e89270d13b83089705d98776f58fd7915", extract: &[],
        }],
        license: "MIT / Apache-2.0", license_url: "https://github.com/Rikorose/DeepFilterNet#license", notice: include_str!("../notices/deepfilternet.txt"),
        prefers_gpu: false, version: 1, label: "Downloading the AI voice cleaner (one time)", shared: false,
    },
    // IS-Net for general use, by the makers of the standard one, as rembg turned it into ONNX. BiRefNet is a little better still, but wants 10 GB of a
    // graphics card or 6 GB of memory for every photo, which most PCs don't have to spare.
    AddonSpec {
        id: "bg-remover-hd", name: "Background remover (high detail)", summary: "Cuts out hair, fur, leaves and spokes that the standard one misses. Quickest on a graphics card.", category: Category::Photo,
        used_by: &["Edit photos"], folder: "bg-remover-hd", early: false, requires: &["onnx-directml"],
        artifacts: &[Artifact {
            url: "https://github.com/danielgatis/rembg/releases/download/v0.0.0/isnet-general-use.onnx", file: "isnet-general-use.onnx",
            size: 178_648_008, sha256: "60920e99c45464f2ba57bee2ad08c919a52bbf852739e96947fbb4358c0d964a", extract: &[],
        }],
        license: "Apache-2.0", license_url: "https://github.com/xuebinqin/DIS/blob/main/LICENSE.md", notice: include_str!("../notices/isnet.txt"),
        prefers_gpu: true, version: 1, label: "Downloading the detailed background remover (one time)", shared: false,
    },
    // PP-OCRv4 (mobile) by PaddlePaddle, as RapidOCR turned it into ONNX. The addresses name the commits, so what's there can't change. The sums are
    // also the names the models have in the repository's large file storage, and the ones RapidOCR checks for. The characters are the ones inside the reader.
    AddonSpec {
        id: "ocr-offline", name: "Offline OCR", summary: "Reads text in photos and scans, even at an angle. Best for English and Chinese, whatever languages Windows has.", category: Category::Pdf,
        used_by: &["Convert", "Edit PDF", "Edit photos"], folder: "ocr-offline", early: false, requires: &["onnx-directml"],
        artifacts: &[
            Artifact {
                url: "https://huggingface.co/SWHL/RapidOCR/resolve/1cfba2e90fc938db55889873735088de210cc173/PP-OCRv4/ch_PP-OCRv4_det_infer.onnx", file: "ch_PP-OCRv4_det_infer.onnx",
                size: 4_745_517, sha256: "d2a7720d45a54257208b1e13e36a8479894cb74155a5efe29462512d42f49da9", extract: &[],
            },
            Artifact {
                url: "https://huggingface.co/SWHL/RapidOCR/resolve/1cfba2e90fc938db55889873735088de210cc173/PP-OCRv4/ch_PP-OCRv4_rec_infer.onnx", file: "ch_PP-OCRv4_rec_infer.onnx",
                size: 10_857_958, sha256: "48fc40f24f6d2a207a2b1091d3437eb3cc3eb6b676dc3ef9c37384005483683b", extract: &[],
            },
            Artifact {
                url: "https://huggingface.co/SWHL/RapidOCR/resolve/1cfba2e90fc938db55889873735088de210cc173/PP-OCRv1/ch_ppocr_mobile_v2.0_cls_infer.onnx", file: "ch_ppocr_mobile_v2.0_cls_infer.onnx",
                size: 585_532, sha256: "e47acedf663230f8863ff1ab0e64dd2d82b838fceb5957146dab185a89d6215c", extract: &[],
            },
            Artifact {
                url: "https://github.com/PaddlePaddle/PaddleOCR/raw/19ad3d9557f2769f9df2984e391e328b441837f7/ppocr/utils/ppocr_keys_v1.txt", file: "ppocr_keys_v1.txt",
                size: 26_249, sha256: "28b2362ad4ab2dc38769aa72feb535e3a9ddb3fd2a7585a05920e6393b1dc7f7", extract: &[],
            },
        ],
        license: "Apache-2.0", license_url: "https://github.com/RapidAI/RapidOCR/blob/main/LICENSE", notice: include_str!("../notices/rapidocr.txt"),
        prefers_gpu: false, version: 1, label: "Downloading offline OCR (one time)", shared: false,
    },
    // Programs of their own that only run on a graphics card with Vulkan, each with its model beside it. They tell which kind of model they have from
    // the name of its folder, so these two names can't be changed. The debug build of Microsoft's file that's in the archive isn't taken out.
    AddonSpec {
        id: "upscaler", name: "AI upscaler", summary: "Makes small photos and short videos 2 or 4 times as large, with edges and detail drawn anew. Needs a graphics card.", category: Category::Photo,
        used_by: &["Edit photos", "Edit video", "Convert"], folder: "upscaler-models", early: false, requires: &[],
        artifacts: &[Artifact {
            url: "https://github.com/xinntao/Real-ESRGAN/releases/download/v0.2.5.0/realesrgan-ncnn-vulkan-20220424-windows.zip", file: "realesrgan-ncnn-vulkan-20220424-windows.zip",
            size: 45_474_481, sha256: "abc02804e17982a3be33675e4d471e91ea374e65b70167abc09e31acb412802d",
            extract: &[
                Extract { from: "realesrgan-ncnn-vulkan.exe", to: "realesrgan-ncnn-vulkan.exe", size: 6_161_408, sha256: "07e49f7cbb4ede01ae4dd4c399d3a7e5846e3d2085c3128eff881e55cb7b1a0c" },
                Extract { from: "vcomp140.dll", to: "vcomp140.dll", size: 182_704, sha256: "8f72ef2e483465444b2059fc6744d6cb22cd8d8a27f6fa56befd2a42dcd0f78b" },
                Extract { from: "models/realesrgan-x4plus.bin", to: "realesrgan-x4plus.bin", size: 33_424_520, sha256: "713ee713b0353afaa27976f0563a64a5043bd70b9bd8936c2e26e25ebcdbcddf" },
                Extract { from: "models/realesrgan-x4plus.param", to: "realesrgan-x4plus.param", size: 116_029, sha256: "35330ececcea33b6c397a72548e788d5d53becee4734c50b7fada36e89f10a86" },
                Extract { from: "models/realesr-animevideov3-x2.bin", to: "realesr-animevideov3-x2.bin", size: 1_247_368, sha256: "548a36f9c3f4ab8da56cd3b13badf23968bee207b396dad14d04b830e5f2ab2d" },
                Extract { from: "models/realesr-animevideov3-x2.param", to: "realesr-animevideov3-x2.param", size: 3_173, sha256: "b88ff4f00ebf019a7fdac17fdd45a7fd3665d37509efc5baf2e4da2e24420a04" },
                Extract { from: "models/realesr-animevideov3-x4.bin", to: "realesr-animevideov3-x4.bin", size: 1_247_368, sha256: "548a36f9c3f4ab8da56cd3b13badf23968bee207b396dad14d04b830e5f2ab2d" },
                Extract { from: "models/realesr-animevideov3-x4.param", to: "realesr-animevideov3-x4.param", size: 3_077, sha256: "850a248e7c14c27e5bd8cf7265113a9441036a7db63963bb8aa5169d788a435e" },
            ],
        }],
        license: "MIT / BSD-3-Clause", license_url: "https://github.com/xinntao/Real-ESRGAN/blob/master/LICENSE", notice: concat!(include_str!("../notices/realesrgan.txt"), include_str!("../notices/ncnn.txt")),
        prefers_gpu: true, version: 1, label: "Downloading the AI upscaler (one time)", shared: false,
    },
    // The archive holds every model RIFE ever had, which is why it's so large. Only the newest is kept.
    AddonSpec {
        id: "slowmo-ai", name: "Smooth slow motion", summary: "Draws the frames in between, so slowed-down video glides instead of stuttering. Quickest on a graphics card.", category: Category::Video,
        used_by: &["Edit video", "Clips"], folder: "rife-v4.6", early: false, requires: &[],
        artifacts: &[Artifact {
            url: "https://github.com/nihui/rife-ncnn-vulkan/releases/download/20221029/rife-ncnn-vulkan-20221029-windows.zip", file: "rife-ncnn-vulkan-20221029-windows.zip",
            size: 431_540_241, sha256: "d8e4d772d26cd8006ef0ad0bc82eb191b53c68677d1ae2f42506d74cbbbea606",
            extract: &[
                Extract { from: "rife-ncnn-vulkan-20221029-windows/rife-ncnn-vulkan.exe", to: "rife-ncnn-vulkan.exe", size: 6_974_464, sha256: "4b970319db2814c82b15fceed8193151560a676a9eb63f20d4877be77b98f44f" },
                Extract { from: "rife-ncnn-vulkan-20221029-windows/vcomp140.dll", to: "vcomp140.dll", size: 181_680, sha256: "54fe6b087528b33c2969143d811eb62f1bd49071d37de9db0745fc079764d698" },
                Extract { from: "rife-ncnn-vulkan-20221029-windows/rife-v4.6/flownet.bin", to: "flownet.bin", size: 10_614_320, sha256: "f334ed2260149ce0188a6dcf049844e8b0cdd912e01cbcfb63553157d2508958" },
                Extract { from: "rife-ncnn-vulkan-20221029-windows/rife-v4.6/flownet.param", to: "flownet.param", size: 16_749, sha256: "28df14d57a225725ee5386f52eba422488450d37c9f40800ed4f62e8ba846692" },
            ],
        }],
        license: "MIT", license_url: "https://github.com/nihui/rife-ncnn-vulkan/blob/master/LICENSE", notice: concat!(include_str!("../notices/rife.txt"), include_str!("../notices/ncnn.txt")),
        prefers_gpu: true, version: 1, label: "Downloading smooth slow motion (one time)", shared: false,
    },
    // Carve's ONNX export of the original big-lama. It's the one they recommend: their other one is slower and no better.
    AddonSpec {
        id: "magic-eraser", name: "Magic eraser", summary: "Takes people, cables and litter out of photos and paints what’s behind them.", category: Category::Photo,
        used_by: &["Edit photos"], folder: "magic-eraser", early: false, requires: &["onnx-directml"],
        artifacts: &[Artifact {
            url: "https://huggingface.co/Carve/LaMa-ONNX/resolve/c3c0c9e468934d62e79c329e35d82dd09ff8c444/lama_fp32.onnx", file: "lama_fp32.onnx",
            size: 208_044_816, sha256: "1faef5301d78db7dda502fe59966957ec4b79dd64e16f03ed96913c7a4eb68d6", extract: &[],
        }],
        license: "Apache-2.0", license_url: "https://github.com/advimman/lama/blob/main/LICENSE", notice: include_str!("../notices/lama.txt"),
        prefers_gpu: false, version: 1, label: "Downloading the magic eraser (one time)", shared: false,
    },
    // OPUS-MT, one model for each pair of languages. Both the makers and the ONNX Community, who converted these, say what license they're under.
    // Each has a part that reads and a part that writes, which always go together, and a list of the pieces of words they know.
    AddonSpec {
        id: "translate-en-es", name: "English to Spanish", summary: "Translates captions and text from English to Spanish on this PC. Nothing is sent anywhere.", category: Category::Audio,
        used_by: &["Convert", "Edit video"], folder: "translate-en-es", early: false, requires: &["onnx-directml"],
        artifacts: &[
            Artifact { url: "https://huggingface.co/onnx-community/opus-mt-en-es/resolve/b5eba94a023a1954c90401b43537f479f962981d/onnx/encoder_model_quantized.onnx", file: "encoder_model_quantized.onnx", size: 52_875_078, sha256: "13ec84a3afebfe97cae004a5f39881ea38541308514ec26c18a0b807476d6fba", extract: &[] },
            Artifact { url: "https://huggingface.co/onnx-community/opus-mt-en-es/resolve/b5eba94a023a1954c90401b43537f479f962981d/onnx/decoder_model_merged_quantized.onnx", file: "decoder_model_merged_quantized.onnx", size: 193_290_224, sha256: "832c4e0c1630a401f3115f0fcb08922f473b7f4996a5371d02ff880dc55f9399", extract: &[] },
            Artifact { url: "https://huggingface.co/onnx-community/opus-mt-en-es/resolve/b5eba94a023a1954c90401b43537f479f962981d/tokenizer.json", file: "tokenizer.json", size: 6_262_682, sha256: "285eb29e7155ee48851a77960797813f86a125f70d2c1a124f613f1fbd2b19c3", extract: &[] },
        ],
        license: "CC-BY-4.0", license_url: "https://creativecommons.org/licenses/by/4.0/", notice: include_str!("../notices/opus-mt.txt"),
        prefers_gpu: false, version: 1, label: "Downloading the translator (one time)", shared: false,
    },
    AddonSpec {
        id: "translate-en-fr", name: "English to French", summary: "Translates captions and text from English to French on this PC. Nothing is sent anywhere.", category: Category::Audio,
        used_by: &["Convert", "Edit video"], folder: "translate-en-fr", early: false, requires: &["onnx-directml"],
        artifacts: &[
            Artifact { url: "https://huggingface.co/onnx-community/opus-mt-en-fr/resolve/060ab253b6aae185f277c1e048fb0cf61a02c6c0/onnx/encoder_model_quantized.onnx", file: "encoder_model_quantized.onnx", size: 50_065_734, sha256: "b6190be92972c9674abb94561dcffc12d89463269748be0db459974037319b79", extract: &[] },
            Artifact { url: "https://huggingface.co/onnx-community/opus-mt-en-fr/resolve/060ab253b6aae185f277c1e048fb0cf61a02c6c0/onnx/decoder_model_merged_quantized.onnx", file: "decoder_model_merged_quantized.onnx", size: 179_221_556, sha256: "6e95be4cb0e4243202a6ab6ad77db65a419eea13cfda7b05735c3cf1306de2f8", extract: &[] },
            Artifact { url: "https://huggingface.co/onnx-community/opus-mt-en-fr/resolve/060ab253b6aae185f277c1e048fb0cf61a02c6c0/tokenizer.json", file: "tokenizer.json", size: 5_637_839, sha256: "8391785c1a2139e7af4678571ccd8dc654ecbb72e4be186940f65d7c604f0246", extract: &[] },
        ],
        license: "CC-BY-4.0", license_url: "https://creativecommons.org/licenses/by/4.0/", notice: include_str!("../notices/opus-mt.txt"),
        prefers_gpu: false, version: 1, label: "Downloading the translator (one time)", shared: false,
    },
    AddonSpec {
        id: "translate-en-de", name: "English to German", summary: "Translates captions and text from English to German on this PC. Nothing is sent anywhere.", category: Category::Audio,
        used_by: &["Convert", "Edit video"], folder: "translate-en-de", early: false, requires: &["onnx-directml"],
        artifacts: &[
            Artifact { url: "https://huggingface.co/onnx-community/opus-mt-en-de/resolve/b4306231768977e5956c21c26c3ae14d6b2713c4/onnx/encoder_model_quantized.onnx", file: "encoder_model_quantized.onnx", size: 49_342_278, sha256: "94ae6a9149aca29ef31a58bb8ccc1c3df3720840caef890ccc6cde73c94cb0f4", extract: &[] },
            Artifact { url: "https://huggingface.co/onnx-community/opus-mt-en-de/resolve/b4306231768977e5956c21c26c3ae14d6b2713c4/onnx/decoder_model_merged_quantized.onnx", file: "decoder_model_merged_quantized.onnx", size: 175_598_624, sha256: "492004d70327f4552fbddba033f8d8ce946edb87b66cbf8f9a7b41d14fe683cc", extract: &[] },
            Artifact { url: "https://huggingface.co/onnx-community/opus-mt-en-de/resolve/b4306231768977e5956c21c26c3ae14d6b2713c4/tokenizer.json", file: "tokenizer.json", size: 5_498_450, sha256: "8e0fcf45621ea87fa680c7f9969c37a7f819c1f4c7658a2e6e0879b866a14b17", extract: &[] },
        ],
        license: "CC-BY-4.0", license_url: "https://creativecommons.org/licenses/by/4.0/", notice: include_str!("../notices/opus-mt.txt"),
        prefers_gpu: false, version: 1, label: "Downloading the translator (one time)", shared: false,
    },
    // Kokoro, the smaller version the ONNX Community made, with nine of its English voices. How words are said comes from Misaki's own dictionaries,
    // which the model was taught with. Everything else Misaki needs, among it a program under the GPL, isn't here: phones.rs does that.
    AddonSpec {
        id: "voiceover", name: "AI narrator", summary: "Reads your script aloud in natural English voices, American or British.", category: Category::Audio,
        used_by: &["Edit video", "Edit audio"], folder: "voiceover", early: false, requires: &["onnx-directml"],
        artifacts: &[
            Artifact { url: "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/1939ad2a8e416c0acfeecc08a694d14ef25f2231/onnx/model_quantized.onnx", file: "model_quantized.onnx", size: 92_361_116, sha256: "fbae9257e1e05ffc727e951ef9b9c98418e6d79f1c9b6b13bd59f5c9028a1478", extract: &[] },
            Artifact { url: "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/1939ad2a8e416c0acfeecc08a694d14ef25f2231/tokenizer.json", file: "tokenizer.json", size: 3_497, sha256: "77a02c8e164413299b4b4c403b14f8e0e1c1b727db4d46a09d6327b861060a34", extract: &[] },
            Artifact { url: "https://github.com/hexgrad/misaki/raw/fba1236595f2d2bf21d414ba6e57d25256afada3/misaki/data/us_gold.json", file: "us_gold.json", size: 3_000_469, sha256: "dc414872a49a28ae6c141463d502fd945f3b2fde040484fdc47d00cc4612686f", extract: &[] },
            Artifact { url: "https://github.com/hexgrad/misaki/raw/fba1236595f2d2bf21d414ba6e57d25256afada3/misaki/data/us_silver.json", file: "us_silver.json", size: 3_099_517, sha256: "de8f67be911bb6c659187b4a65fd966b6a30e56350e0f790d763210b053ac475", extract: &[] },
            Artifact { url: "https://github.com/hexgrad/misaki/raw/fba1236595f2d2bf21d414ba6e57d25256afada3/misaki/data/gb_gold.json", file: "gb_gold.json", size: 2_838_552, sha256: "29e62f4b60261c88f7f3c2c7811ca3825978948090b72d2b27d565b729282f71", extract: &[] },
            Artifact { url: "https://github.com/hexgrad/misaki/raw/fba1236595f2d2bf21d414ba6e57d25256afada3/misaki/data/gb_silver.json", file: "gb_silver.json", size: 3_663_898, sha256: "48131e2d92ccc41655f4543e87e0f938e71463eb5a54be7f0693bb712ebb6bce", extract: &[] },
            Artifact { url: "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/1939ad2a8e416c0acfeecc08a694d14ef25f2231/voices/af_heart.bin", file: "af_heart.bin", size: 522_240, sha256: "d583ccff3cdca2f7fae535cb998ac07e9fcb90f09737b9a41fa2734ec44a8f0b", extract: &[] },
            Artifact { url: "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/1939ad2a8e416c0acfeecc08a694d14ef25f2231/voices/af_bella.bin", file: "af_bella.bin", size: 522_240, sha256: "f69d836209b78eb8c66e75e3cda491e26ea838a3674257e9d4e5703cbaf55c8b", extract: &[] },
            Artifact { url: "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/1939ad2a8e416c0acfeecc08a694d14ef25f2231/voices/af_nicole.bin", file: "af_nicole.bin", size: 522_240, sha256: "cd2191ab31b914ed7b318416b0e4440fdf392ddad9106a060819aa600a64f59a", extract: &[] },
            Artifact { url: "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/1939ad2a8e416c0acfeecc08a694d14ef25f2231/voices/am_michael.bin", file: "am_michael.bin", size: 522_240, sha256: "1d1f21dd8da39c30705cd4c75d039d265e9bc4a2a93ed09bc9e1b1225eb95ba1", extract: &[] },
            Artifact { url: "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/1939ad2a8e416c0acfeecc08a694d14ef25f2231/voices/am_fenrir.bin", file: "am_fenrir.bin", size: 522_240, sha256: "c27989f741f7ee34d273a39d8a595cc0837d35f5ced9a29b7cc162614616df43", extract: &[] },
            Artifact { url: "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/1939ad2a8e416c0acfeecc08a694d14ef25f2231/voices/am_puck.bin", file: "am_puck.bin", size: 522_240, sha256: "fcf73c989033e9233e0b98713eca600c8c74dcc1614b37009d5450ff4a2274a0", extract: &[] },
            Artifact { url: "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/1939ad2a8e416c0acfeecc08a694d14ef25f2231/voices/bf_emma.bin", file: "bf_emma.bin", size: 522_240, sha256: "669fe0647f9dd04fcab92f1439a40eeb4c8b4ab1f82e4996fe3d918ce4a63b73", extract: &[] },
            Artifact { url: "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/1939ad2a8e416c0acfeecc08a694d14ef25f2231/voices/bm_george.bin", file: "bm_george.bin", size: 522_240, sha256: "c4b235a4c1f2cd3b939fed08b899ce9385638b763f7b73a59616c4fc9bd6c9bc", extract: &[] },
            Artifact { url: "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/1939ad2a8e416c0acfeecc08a694d14ef25f2231/voices/bm_fable.bin", file: "bm_fable.bin", size: 522_240, sha256: "f889083196807b4adb15e9204252165f503b8d33d3982e681c52443c49d798f1", extract: &[] },
        ],
        license: "Apache-2.0", license_url: "https://huggingface.co/hexgrad/Kokoro-82M", notice: include_str!("../notices/kokoro.txt"),
        prefers_gpu: false, version: 1, label: "Downloading the AI narrator (one time)", shared: false,
    },
    // ONNX Runtime 1.24.4, the newest one Microsoft has made with DirectML (there are newer ones without it). The package comes from NuGet, which
    // signs it. Its sum was worked out from the file, whose SHA-512 is the one in NuGet's catalogue, and the program inside is signed by Microsoft.
    // DirectML.dll isn't in it: that's part of Windows. Microsoft's newer copy is a 202 MB package under terms of its own, so it isn't fetched.
    AddonSpec {
        id: "onnx-directml", name: "Modern AI Runtime", summary: "Runs newer AI add-ons on your graphics card. It’s added by itself with the first one that needs it.", category: Category::Workflow,
        used_by: &[], folder: "onnx-directml", early: false, requires: &[],
        artifacts: &[Artifact {
            url: "https://api.nuget.org/v3-flatcontainer/microsoft.ml.onnxruntime.directml/1.24.4/microsoft.ml.onnxruntime.directml.1.24.4.nupkg", file: "onnxruntime-directml-1.24.4.nupkg",
            size: 12_458_649, sha256: "57e9f11b73437bef7a309496135d4c1f96b1a8e9ddba60013fa27bfc1d788681",
            extract: &[
                Extract { from: "runtimes/win-x64/native/onnxruntime.dll", to: "onnxruntime.dll", size: 17_328_152, sha256: "e7eedec6a6f26dc39dc948276a75ef6d2bee3fff944d874ceed0bbd3b97bff40" },
                Extract { from: "runtimes/win-x64/native/onnxruntime_providers_shared.dll", to: "onnxruntime_providers_shared.dll", size: 22_040, sha256: "265c8daf29637cb259cac8be9f08f2cd45f3883f0f0e4949cbfddd5b4cbec3b6" },
                Extract { from: "ThirdPartyNotices.txt", to: "ThirdPartyNotices.txt", size: 331_175, sha256: "fb0af774b4d7cffc5b9d046f2aaeade2f37df2f80abf8033c95dfffcc77a8866" },
            ],
        }],
        license: "MIT", license_url: "https://github.com/microsoft/onnxruntime/blob/main/LICENSE", notice: include_str!("../notices/onnxruntime.txt"),
        prefers_gpu: true, version: 1, label: "Downloading the AI runtime (one time)", shared: true,
    },
];

/// A file an add-on is made of once it's installed.
struct Piece { name: &'static str, size: u64, sha256: &'static str }
impl Artifact {
    fn pieces(&self) -> Vec<Piece> {
        if self.extract.is_empty() { return vec![Piece { name: self.file, size: self.size, sha256: self.sha256 }] }
        self.extract.iter().map(|e| Piece { name: e.to, size: e.size, sha256: e.sha256 }).collect()
    }
}
impl AddonSpec {
    fn pieces(&self) -> Vec<Piece> { self.artifacts.iter().flat_map(Artifact::pieces).collect() }
    fn download(&self) -> u64 { self.artifacts.iter().map(|a| a.size).sum() }
}

fn spec<'a>(all: &'a [AddonSpec], id: &str) -> Res<&'a AddonSpec> { all.iter().find(|s| s.id == id).ok_or_else(|| "This add-on doesn't exist.".into()) }

/// An add-on and everything it needs, in the order they have to be installed.
fn order<'a>(all: &'a [AddonSpec], id: &str) -> Res<Vec<&'a AddonSpec>> {
    fn add<'a>(all: &'a [AddonSpec], id: &str, open: &mut Vec<&'a str>, out: &mut Vec<&'a AddonSpec>) -> Res {
        if out.iter().any(|s| s.id == id) { return Ok(()) }
        let s = spec(all, id)?;
        if open.contains(&s.id) { return Err("These add-ons need each other, so neither can be installed.".into()) }
        open.push(s.id);
        for r in s.requires { add(all, r, open, out)?; }
        open.pop();
        out.push(s);
        Ok(())
    }
    let mut out = vec![];
    add(all, id, &mut vec![], &mut out)?;
    Ok(out)
}

#[derive(Serialize, Debug)]
pub struct AddonStatus {
    pub id: &'static str, pub name: &'static str, pub summary: &'static str, pub category: Category,
    pub installed: bool,
    /// It's there, but a file isn't as long as it should be. `verify` looks closer.
    pub damaged: bool,
    /// What it takes up on the drive, and how large the download is.
    pub bytes: u64, pub size: u64,
    /// What there is of a download that was cut off.
    pub partial: u64,
    pub version: u32,
    pub deps: Vec<&'static str>,
    /// Installed ones that need it.
    pub dependents: Vec<&'static str>,
    pub used_by: Vec<&'static str>,
    pub license: &'static str, pub license_url: &'static str,
    pub prefers_gpu: bool, pub shared: bool,
    /// Where it is, if that's one of the folders from before there was a list.
    pub legacy_path: Option<PathBuf>,
}
/// Shared ones that nothing needs any more.
#[derive(Serialize, Debug, PartialEq)]
pub struct Removed { pub unused: Vec<&'static str> }
/// Where everything went, and how many of the old files couldn't be deleted because something has them open.
#[derive(Serialize, Debug)]
pub struct Moved { pub dir: PathBuf, pub left: usize }
/// The add-ons folder. `missing` is when somebody's own isn't there, such as on a drive that isn't plugged in.
#[derive(Serialize)]
pub struct Place { dir: PathBuf, own: bool, missing: bool, free: Option<u64> }

/// The list, and where things are. Tests have lists and folders of their own.
#[derive(Clone)]
struct Shelf { all: &'static [AddonSpec], /** Decant's folder. */ local: PathBuf, /** The one somebody picked. */ own: Option<PathBuf> }

/// Something that has to stay as it is for a while: a model that's been let go of, which mustn't be opened again just yet.
type Held = Box<dyn Any>;

impl Shelf {
    fn base(&self) -> PathBuf { self.own.clone().unwrap_or_else(|| self.local.join("addons")) }
    /// The folder to show to somebody. Without one of their own, the early add-ons are beside `addons`, not in it.
    fn shown(&self) -> PathBuf { self.own.clone().unwrap_or_else(|| self.local.clone()) }
    /// Where an add-on is put.
    fn home(&self, s: &AddonSpec) -> PathBuf { if self.own.is_none() && s.early { self.local.join(s.folder) } else { self.base().join(s.folder) } }
    /// Everywhere it may be, the likeliest first.
    fn homes(&self, s: &AddonSpec) -> Vec<PathBuf> {
        let mut all = vec![self.home(s)];
        for d in [Some(self.local.join("addons").join(s.folder)), s.early.then(|| self.local.join(s.folder))].into_iter().flatten() { if !all.contains(&d) { all.push(d); } }
        all
    }
    fn found(&self, s: &AddonSpec) -> Option<PathBuf> { self.homes(s).into_iter().find(|d| s.pieces().iter().all(|p| d.join(p.name).is_file())) }
    fn bits(&self) -> PathBuf { self.base().join(".partial") }
    /// What there is of an unfinished download. Always the same name, so the next go finds it.
    fn part(&self, s: &AddonSpec, n: usize) -> PathBuf { self.bits().join(if n == 0 { format!("{}.part", s.id) } else { format!("{}.{n}.part", s.id) }) }
    fn notice(&self, s: &AddonSpec) -> PathBuf { self.base().join("licenses").join(format!("{}.txt", s.id)) }
    fn dependents(&self, id: &str) -> Vec<&'static AddonSpec> {
        self.all.iter().filter(|s| s.id != id && self.found(s).is_some() && order(self.all, s.id).is_ok_and(|o| o.iter().any(|d| d.id == id))).collect()
    }

    fn list(&self) -> Vec<AddonStatus> {
        self.all.iter().map(|s| {
            let at = self.found(s);
            let sizes: Vec<_> = at.iter().flat_map(|d| s.pieces().into_iter().map(|p| (length(&d.join(p.name)), p.size))).collect();
            AddonStatus {
                id: s.id, name: s.name, summary: s.summary, category: s.category, installed: at.is_some(), damaged: sizes.iter().any(|(is, should)| is != should),
                bytes: sizes.iter().map(|s| s.0).sum(), size: s.download(), partial: (0..s.artifacts.len()).map(|n| length(&self.part(s, n))).sum(),
                version: s.version, deps: s.requires.to_vec(), dependents: self.dependents(s.id).iter().map(|d| d.id).collect(), used_by: s.used_by.to_vec(),
                license: s.license, license_url: s.license_url, prefers_gpu: s.prefers_gpu, shared: s.shared,
                legacy_path: at.filter(|d| s.early && *d == self.local.join(s.folder)),
            }
        }).collect()
    }

    /// Whether every file is exactly the one it should be.
    fn sound(&self, s: &AddonSpec, dir: &Path) -> Res<bool> {
        for p in s.pieces() { if !right(&dir.join(p.name), &p)? { return Ok(false) } }
        Ok(true)
    }
    fn verify(&self, id: &str) -> Res<bool> {
        let s = spec(self.all, id)?;
        self.sound(s, &self.found(s).ok_or("This add-on isn't installed.")?)
    }

    /// Installs an add-on and what it needs, or puts right whatever is wrong with them. What's fine already is left alone.
    fn install(&self, id: &str, ctx: &Ctx) -> Res { self.install_from(id, ctx, net::resumable) }
    fn install_from(&self, id: &str, ctx: &Ctx, fetch: impl Fn(&Want, &Path, &Path, &Ctx) -> Res) -> Res {
        if let Some(o) = &self.own { if !o.is_dir() { return Err(AWAY.into()) } }
        let mut todo = vec![];
        for s in order(self.all, id)? {
            if let Some(d) = self.found(s) { if self.sound(s, &d)? { continue } }
            let home = self.home(s);
            for (n, a) in s.artifacts.iter().enumerate() {
                let mut whole = true;
                for p in a.pieces() { whole = whole && right(&home.join(p.name), &p)?; }
                if !whole { todo.push((s, n, a)); }
            }
        }
        let all: u64 = todo.iter().map(|t| t.2.size).sum();
        let more: u64 = todo.iter().map(|(s, n, a)| a.size.saturating_sub(length(&self.part(s, *n))) + a.extract.iter().map(|e| e.size).sum::<u64>()).sum();
        net::fits(&self.base(), more)?;
        let mut done = 0;
        for (s, n, a) in &todo {
            let (from, share) = (done as f32 / all as f32, a.size as f32 / all as f32);
            let whole = ctx.clone();
            let mut mine = Ctx::new(ctx.cancel.clone(), move |p, text| whole.progress(p.map(|p| from + p * share), text));
            mine.keep = ctx.keep;
            let (home, want) = (self.home(s), Want { url: a.url, size: a.size, sha256: a.sha256, label: s.label });
            if a.extract.is_empty() { fetch(&want, &self.part(s, *n), &home.join(a.file), &mine)?; }
            else {
                let zip = self.bits().join(format!("{}.zip", s.id));
                fetch(&want, &self.part(s, *n), &zip, &mine)?;
                let out = unpack(&zip, a.extract, &self.bits(), &home);
                let _ = std::fs::remove_file(&zip);
                out?;
            }
            done += a.size;
        }
        for s in order(self.all, id)? {
            let (note, home) = (self.notice(s), self.home(s));
            if todo.iter().any(|t| t.0.id == s.id) {
                std::fs::create_dir_all(note.parent().unwrap()).and_then(|()| std::fs::write(&note, s.notice)).map_err(|e| format!("Can't save to {}: {e}", note.display()))?;
                // A damaged one somewhere else would only be in the way.
                for d in self.homes(s).iter().filter(|d| **d != home) { for p in s.pieces() { let _ = std::fs::remove_file(d.join(p.name)); } let _ = std::fs::remove_dir(d); }
            }
        }
        let _ = std::fs::remove_dir(self.bits());
        Ok(())
    }

    /// `release` lets go of whatever has the files open, which has to come first: Windows doesn't delete a file that's in use.
    fn remove(&self, id: &str, force: bool, release: impl FnOnce(&str) -> Res<Held>) -> Res<Removed> {
        let s = spec(self.all, id)?;
        if !force && !self.dependents(id).is_empty() { return Err("Other add-ons need this one. Remove them first.".into()) }
        let needed = order(self.all, id).unwrap_or_default();
        let _held = release(id)?;
        for d in self.homes(s) {
            for p in s.pieces() { gone(&d.join(p.name)).map_err(|e| format!("Couldn't delete this add-on: {e}"))?; }
            // Only if there's nothing else in it.
            let _ = std::fs::remove_dir(&d);
        }
        for n in 0..s.artifacts.len() { gone(&self.part(s, n)).map_err(|e| format!("Couldn't delete this add-on: {e}"))?; }
        let _ = gone(&self.notice(s));
        for d in [self.bits(), self.base().join("licenses")] { let _ = std::fs::remove_dir(d); }
        Ok(Removed { unused: needed.iter().filter(|r| r.id != id && r.shared && self.found(r).is_some() && self.dependents(r.id).is_empty()).map(|r| r.id).collect() })
    }

    /// Every file that belongs to an add-on, and where it would be on another shelf.
    fn routes(&self, to: &Shelf) -> Vec<(PathBuf, PathBuf)> {
        let mut all = vec![];
        for s in self.all {
            if let Some(d) = self.found(s) { all.extend(s.pieces().iter().map(|p| (d.join(p.name), to.home(s).join(p.name)))); }
            all.extend((0..s.artifacts.len()).map(|n| (self.part(s, n), to.part(s, n))));
            all.push((self.notice(s), to.notice(s)));
        }
        all.retain(|(a, b)| a != b && a.is_file());
        all
    }
    /// Moves everything to another shelf, or nothing. `keep` writes down where things are now, once they all are.
    fn move_to(&self, to: &Shelf, ctx: &Ctx, keep: impl FnOnce() -> Res) -> Res<usize> {
        let routes = self.routes(to);
        let base = to.base();
        let total: u64 = routes.iter().map(|r| length(&r.0)).sum();
        // On the same drive a file only changes its address.
        if self.base().components().next() != base.components().next() { net::fits(&base, total)?; }
        let (mut did, mut made, mut done) = (vec![], vec![], 0u64);
        let go = || -> Res {
            for (a, b) in &routes {
                ctx.check()?;
                let bytes = length(a);
                made.extend(make_dirs(b.parent().unwrap()).map_err(|e| format!("Can't save to {}: {e}", base.display()))?);
                did.push((a, b, carry(a, b, |n| ctx.progress((done + n) as f32 / total.max(1) as f32, "Moving add-ons"), ctx)?));
                done += bytes;
            }
            keep()
        };
        if let Err(e) = go() {
            for (a, b, how) in did.iter().rev() { let _ = match how { How::Renamed => patient(|| std::fs::rename(b, a)), How::Copied => gone(b), How::Had => Ok(()) }; }
            for d in made.iter().rev() { let _ = std::fs::remove_dir(d); }
            return Err(e)
        }
        let left = did.iter().filter(|(a, _, how)| !matches!(how, How::Renamed) && gone(a).is_err()).count();
        for (a, _) in &routes { let _ = std::fs::remove_dir(a.parent().unwrap()); }
        // `addons` in Decant's own folder, or the folder that was picked before. Only ever when it's empty.
        let _ = std::fs::remove_dir(self.base());
        Ok(left)
    }
}

fn length(p: &Path) -> u64 { std::fs::metadata(p).map(|m| m.len()).unwrap_or(0) }
fn right(at: &Path, p: &Piece) -> Res<bool> { Ok(at.is_file() && length(at) == p.size && net::same(at, p.sha256)?) }
fn gone(p: &Path) -> std::io::Result<()> { patient(|| match std::fs::remove_file(p) { Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()), r => r }) }
/// Makes a folder and the ones it's in. Says which weren't there.
fn make_dirs(d: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut new: Vec<_> = d.ancestors().take_while(|a| !a.as_os_str().is_empty() && !a.exists()).map(Path::to_path_buf).collect();
    std::fs::create_dir_all(d)?;
    new.reverse();
    Ok(new)
}

enum How { Renamed, Copied, /** The very same file was there already. */ Had }
/// Brings a file to another place. The old one stays if it had to be copied.
fn carry(a: &Path, b: &Path, far: impl Fn(u64), ctx: &Ctx) -> Res<How> {
    let failed = |e: std::io::Error| format!("Can't save to {}: {e}", b.parent().unwrap().display());
    if b.exists() {
        // The licences are Decant's own to write again. Anything else may be somebody's.
        if b.is_file() && (b.extension() == Some("txt".as_ref()) && length(b) < 1 << 20 || length(a) == length(b) && net::hash(a)? == net::hash(b)?) { return Ok(How::Had) }
        return Err(format!("There's a different file at {} already. Choose another folder.", b.display()))
    }
    match patient(|| std::fs::rename(a, b)) {
        Ok(()) => Ok(How::Renamed),
        Err(e) if e.kind() == std::io::ErrorKind::CrossesDevices => copy(a, b, far, ctx).map(|()| How::Copied),
        Err(e) => Err(failed(e)),
    }
}
/// For when it's another drive. The copy is read back before it counts.
fn copy(a: &Path, b: &Path, far: impl Fn(u64), ctx: &Ctx) -> Res {
    let failed = |e: std::io::Error| format!("Can't save to {}: {e}", b.parent().unwrap().display());
    let mut new = tempfile::Builder::new().prefix(".moving-").tempfile_in(b.parent().unwrap()).map_err(failed)?;
    let mut from = std::fs::File::open(a).map_err(failed)?;
    let (mut buf, mut n) = (vec![0; 1 << 20], 0);
    loop {
        ctx.check()?;
        let got = from.read(&mut buf).map_err(failed)?;
        if got == 0 { break }
        new.write_all(&buf[..got]).map_err(failed)?;
        n += got as u64;
        far(n);
    }
    new.as_file().sync_all().map_err(failed)?;
    let new = new.into_temp_path();
    if net::hash(&new)? != net::hash(a)? { return Err("The copy didn't match the original, so nothing was moved. Try again.".into()) }
    new.persist_noclobber(b).map_err(|e| failed(e.error))
}

/// Whether a name from an archive stays inside the folder it's unpacked in.
pub fn inside(name: &str) -> bool {
    let name = name.strip_suffix('/').unwrap_or(name);
    !name.contains(['\\', ':', '\0']) && name.split('/').all(|p| !p.is_empty() && !p.ends_with(['.', ' ']))
}
/// Takes what's listed out of an archive, checks it, and only then puts it where it belongs. An archive with a name in it that leads
/// anywhere else isn't touched at all, even if nobody asked for that file.
fn unpack(zip: &Path, list: &[Extract], beside: &Path, to: &Path) -> Res {
    let broken = |e: &dyn std::fmt::Display| format!("Couldn't unpack this add-on: {e}");
    let mut all = zip::ZipArchive::new(std::fs::File::open(zip).map_err(|e| broken(&e))?).map_err(|e| broken(&e))?;
    let mut names = vec![];
    for i in 0..all.len() {
        let f = all.by_index(i).map_err(|e| broken(&e))?;
        let name = f.name().map(|n| n.to_string()).unwrap_or_default();
        if !inside(&name) || f.is_symlink() { return Err("This download tries to put files outside its own folder, so it wasn't used.".into()) }
        names.push(name);
    }
    let new = tempfile::Builder::new().prefix("new-").tempdir_in(beside).map_err(|e| broken(&e))?;
    for e in list {
        if !inside(e.to) || e.to.contains('/') { return Err(broken(&e.to)) }
        let at = names.iter().position(|n| n == e.from).ok_or_else(|| broken(&e.from))?;
        let out = new.path().join(e.to);
        // No more than it should be, whatever the archive says.
        std::io::copy(&mut all.by_index(at).map_err(|e| broken(&e))?.take(e.size + 1), &mut std::fs::File::create(&out).map_err(|e| broken(&e))?).map_err(|e| broken(&e))?;
        if length(&out) != e.size || !net::same(&out, e.sha256)? { return Err("The download arrived damaged, so it wasn't used. Try again.".into()) }
    }
    std::fs::create_dir_all(to).map_err(|e| broken(&e))?;
    // A virus scanner likes to look at a new program first.
    for e in list { patient(|| std::fs::rename(new.path().join(e.to), to.join(e.to))).map_err(|e| broken(&e))?; }
    Ok(())
}

// ---------------------------------------------------------------- the one shelf Decant has

static SHELF: RwLock<Option<Shelf>> = RwLock::new(None);
static TELL: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();
const AWAY: &str = "The add-ons folder isn't there. Connect its drive, or choose another folder in Settings.";
const NOTE: &str = "addons.json";

/// Where things are is read from a small file of its own, because it has to be known before the page is there to ask.
pub fn set_home(local: &Path) {
    let local = plain(local);
    let own = std::fs::read(local.join(NOTE)).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()).and_then(|v| Some(PathBuf::from(v["dir"].as_str()?))).filter(|d| d.is_absolute());
    *SHELF.write().unwrap_or_else(|p| p.into_inner()) = Some(Shelf { all: ADDONS, local, own });
}
/// Called whenever something is installed, removed or moved, by whatever part of Decant.
pub fn on_change(tell: impl Fn() + Send + Sync + 'static) { let _ = TELL.set(Box::new(tell)); }
fn changed() { if let Some(t) = TELL.get() { t() } }
fn shelf() -> Shelf {
    SHELF.read().unwrap_or_else(|p| p.into_inner()).clone().unwrap_or_else(|| Shelf { all: ADDONS, local: std::env::temp_dir().join("decant-addons"), own: None })
}
fn write_down(s: &Shelf) -> Res {
    let failed = |e: std::io::Error| format!("Can't save to {}: {e}", s.local.display());
    let Some(own) = &s.own else { return gone(&s.local.join(NOTE)).map_err(failed) };
    let mut new = tempfile::Builder::new().prefix("addons-").tempfile_in(&s.local).map_err(failed)?;
    new.write_all(serde_json::json!({ "dir": own }).to_string().as_bytes()).and_then(|()| new.as_file().sync_all()).map_err(failed)?;
    let new = new.into_temp_path();
    patient(|| std::fs::rename(&new, s.local.join(NOTE))).map_err(failed)
}

/// One change at a time.
static ONE: Mutex<()> = Mutex::new(());
fn turn(ctx: &Ctx) -> Res<MutexGuard<'static, ()>> {
    loop {
        match ONE.try_lock() {
            Ok(one) => return Ok(one),
            Err(TryLockError::Poisoned(p)) => return Ok(p.into_inner()),
            Err(TryLockError::WouldBlock) => { ctx.check()?; std::thread::sleep(std::time::Duration::from_millis(50)); }
        }
    }
}
fn now() -> Res<MutexGuard<'static, ()>> {
    match ONE.try_lock() {
        Ok(one) => Ok(one),
        Err(TryLockError::Poisoned(p)) => Ok(p.into_inner()),
        Err(TryLockError::WouldBlock) => Err("Another add-on is still being downloaded or moved. Let it finish, or cancel it.".into()),
    }
}
/// Models that stay open between uses have to be closed first, and mustn't be opened again until it's over.
fn release(id: &str) -> Res<Held> {
    Ok(match id {
        "bg-remover" => photos::let_go(),
        "vocals-ai" => stems::let_go()?,
        // What the runtime has open can only be closed along with it.
        _ if id == ort::RUNTIME || spec(ADDONS, id)?.requires.contains(&ort::RUNTIME) => { erase::rest(); ort::let_go()? }
        _ => Box::new(()),
    })
}

/// Stands in for a folder somebody has a model in, for tests that need one.
#[cfg(test)]
static STAND_IN: Mutex<Vec<(&str, PathBuf)>> = Mutex::new(vec![]);
#[cfg(test)]
pub fn stand_in(id: &'static str, dir: PathBuf) { STAND_IN.lock().unwrap().insert(0, (id, dir)); }

/// Where an add-on's first file is, or would be.
pub fn file(id: &str) -> PathBuf {
    #[cfg(test)]
    if let Some((_, d)) = STAND_IN.lock().unwrap().iter().find(|s| s.0 == id) { return d.join(spec(ADDONS, id).unwrap().pieces()[0].name) }
    let shelf = shelf();
    let s = spec(shelf.all, id).expect("an add-on that's in the list");
    shelf.found(s).unwrap_or_else(|| shelf.home(s)).join(s.pieces()[0].name)
}
/// Another of its files, which are all in one folder.
pub fn beside(id: &str, name: &str) -> PathBuf { file(id).with_file_name(name) }
/// Whether all of it is there, and everything it needs.
pub fn ready(id: &str) -> bool {
    let shelf = shelf();
    order(shelf.all, id).is_ok_and(|all| all.iter().all(|s| shelf.found(s).is_some() || stands_in(s.id)))
}
#[cfg(not(test))]
fn stands_in(_: &str) -> bool { false }
#[cfg(test)]
fn stands_in(id: &str) -> bool { STAND_IN.lock().unwrap().iter().any(|s| s.0 == id) && file(id).is_file() }
/// The same, for a job that can't go on without it. Fetched first if it isn't there, as part of the job.
pub fn need(id: &str, ctx: &Ctx) -> Res<PathBuf> {
    if !ready(id) {
        // Two jobs started together shouldn't both fetch it.
        let _one = turn(ctx)?;
        if !ready(id) {
            let got = shelf().install(id, ctx);
            changed();
            got?;
        }
    }
    Ok(file(id))
}
/// How large the download is.
pub fn size(id: &str) -> u64 { spec(ADDONS, id).map_or(0, AddonSpec::download) }

pub fn list() -> Vec<AddonStatus> { shelf().list() }
pub fn place() -> Place {
    let s = shelf();
    let dir = s.shown();
    Place { own: s.own.is_some(), missing: !dir.is_dir(), free: net::room(&dir).filter(|_| dir.is_dir()), dir }
}
pub fn install(id: &str, ctx: &Ctx) -> Res {
    let _one = turn(ctx)?;
    let shelf = shelf();
    // One that's being repaired may be open.
    let _held = if shelf.found(spec(shelf.all, id)?).is_some() { release(id)? } else { Box::new(()) };
    let got = shelf.install(id, ctx);
    changed();
    got
}
pub fn remove(id: &str, force: bool) -> Res<Removed> {
    let _one = now()?;
    let r = shelf().remove(id, force, release);
    changed();
    r
}
pub fn verify(id: &str) -> Res<bool> { shelf().verify(id) }

/// The folder to use when somebody picks this one. A drive, or a folder with other things in it, gets one of its own inside.
fn settle_in(picked: &Path, all: &[AddonSpec]) -> PathBuf {
    const NAME: &str = "DecantAddons";
    let ours = |n: &str| ["licenses", ".partial"].contains(&n) || all.iter().any(|s| s.folder == n);
    let busy = std::fs::read_dir(picked).into_iter().flatten().flatten().any(|f| !ours(&f.file_name().to_string_lossy()));
    if (picked.parent().is_none() || busy) && picked.file_name() != Some(NAME.as_ref()) { picked.join(NAME) } else { picked.to_path_buf() }
}
/// Moves every add-on to a folder somebody picked, or back to Decant's own.
pub fn move_dir(picked: Option<PathBuf>, ctx: &Ctx) -> Res<Moved> {
    let _one = now()?;
    let was = shelf();
    let own = match picked {
        Some(p) if !p.is_absolute() || !p.is_dir() => return Err("This folder was moved or deleted.".into()),
        Some(p) => Some(settle_in(&plain(&p), was.all)),
        None => None,
    };
    let to = Shelf { own, ..was.clone() };
    if to.own == was.own { return Ok(Moved { dir: to.shown(), left: 0 }) }
    let _held = (release("bg-remover")?, release("vocals-ai")?, release("onnx-directml")?);
    if let Some(d) = &to.own { std::fs::create_dir_all(d).map_err(|e| format!("Can't save to {}: {e}", d.display()))?; }
    let moved = was.move_to(&to, ctx, || write_down(&to));
    match moved {
        Ok(left) => { *SHELF.write().unwrap_or_else(|p| p.into_inner()) = Some(to.clone()); changed(); Ok(Moved { dir: to.shown(), left }) }
        Err(e) => { if let Some(d) = &to.own { let _ = std::fs::remove_dir(d); } Err(e) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn hex(b: &[u8]) -> &'static str {
        use sha2::{Digest, Sha256};
        Box::leak(Sha256::digest(b).iter().map(|b| format!("{b:02x}")).collect::<String>().into_boxed_str())
    }
    fn artifact(file: &'static str, b: &[u8]) -> Artifact { Artifact { url: "https://example.com/a", file, size: b.len() as u64, sha256: hex(b), extract: &[] } }
    fn addon(id: &'static str, early: bool, requires: &'static [&'static str], artifacts: Vec<Artifact>) -> AddonSpec {
        AddonSpec { id, name: id, summary: "", category: Category::Audio, used_by: &[], folder: id, early, artifacts: artifacts.leak(), requires, license: "MIT", license_url: "", notice: "a licence", prefers_gpu: false, version: 1, label: "", shared: id == "engine" }
    }
    /// The graphics card's part only fits the tool it was built for, so both have to move on together.
    #[test]
    fn faster_captions_are_the_same_tool() {
        let fast = &spec(ADDONS, "whisper-vulkan").unwrap().artifacts[0];
        let own = &crate::extras::WHISPER;
        assert_eq!((fast.url, fast.size, fast.sha256), (own.url, own.size, own.sha256));
        assert_eq!(fast.extract.iter().map(|e| e.to).collect::<Vec<_>>(), own.files);
    }
    /// An early one, and two that share an engine.
    fn few() -> &'static [AddonSpec] {
        vec![addon("old", true, &[], vec![artifact("old.bin", b"old model")]), addon("one", false, &["engine"], vec![artifact("one.bin", b"model one")]), addon("two", false, &["engine"], vec![artifact("two.bin", b"model two")]),
            addon("engine", false, &[], vec![artifact("engine.dll", b"the engine")])].leak()
    }
    fn shelf(d: &Path) -> Shelf { Shelf { all: few(), local: d.to_path_buf(), own: None } }
    /// Instead of the internet. Everything is what it should be.
    fn arrives(w: &Want, _: &Path, to: &Path, _: &Ctx) -> Res {
        let b = [&b"old model"[..], b"model one", b"model two", b"the engine"].into_iter().find(|b| hex(b) == w.sha256).unwrap();
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(to, b).map_err(|e| e.to_string())
    }
    fn free(_: &str) -> Res<Held> { Ok(Box::new(())) }
    fn files(d: &Path) -> Vec<String> {
        let mut all = vec![];
        let mut open = vec![d.to_path_buf()];
        while let Some(p) = open.pop() { for f in std::fs::read_dir(p).into_iter().flatten().flatten() { if f.path().is_dir() { open.push(f.path()) } else { all.push(f.path().strip_prefix(d).unwrap().to_string_lossy().replace('\\', "/")) } } }
        all.sort();
        all
    }

    #[test]
    fn the_list_holds_together() {
        let mut ids: Vec<_> = ADDONS.iter().map(|a| a.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), ADDONS.len(), "every id is its own");
        let mut places = vec![];
        for a in ADDONS {
            assert!(order(ADDONS, a.id).is_ok_and(|o| o.last().unwrap().id == a.id), "{} needs something that isn't there, or itself", a.id);
            assert!(!a.artifacts.is_empty() && !a.name.is_empty() && !a.license.is_empty() && a.notice.len() > 500 && a.version > 0, "{}", a.id);
            assert!(a.license_url.starts_with("https://"));
            for f in a.artifacts {
                let u = tauri::Url::parse(f.url).unwrap();
                assert!(u.scheme() == "https" && u.domain().is_some_and(|d| ["github.com", "huggingface.co", "api.nuget.org"].contains(&d)), "{}", f.url);
                for e in f.extract { assert!(inside(e.from) && inside(e.to)); }
            }
            let sums = a.artifacts.iter().map(|f| f.sha256).chain(a.pieces().iter().map(|p| p.sha256)).collect::<Vec<_>>();
            for s in sums {
                assert!(s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')), "{}: {s}", a.id);
                let mut used: Vec<_> = s.bytes().collect();
                used.sort();
                used.dedup();
                assert!(used.len() > 8, "{}: nobody's file adds up to {s}", a.id);
            }
            for p in a.pieces() { assert!(p.size > 0 && inside(p.name) && !p.name.contains('/')); places.push((a.folder, p.name)); }
        }
        let all = places.len();
        places.sort();
        places.dedup();
        assert_eq!(places.len(), all, "no two write the same file");
    }

    #[test]
    fn what_is_needed_comes_first_and_never_goes_round() {
        let all = few();
        assert_eq!(order(all, "one").unwrap().iter().map(|s| s.id).collect::<Vec<_>>(), ["engine", "one"]);
        let round = [addon("a", false, &["b"], vec![]), addon("b", false, &["c"], vec![]), addon("c", false, &["a"], vec![])];
        assert!(order(&round, "a").is_err());
        assert!(order(&[addon("a", false, &["gone"], vec![])], "a").is_err());
    }

    #[test]
    fn models_from_before_are_found_where_they_are() {
        let d = tempfile::tempdir().unwrap();
        let s = Shelf { all: ADDONS, local: d.path().to_path_buf(), own: None };
        assert!(s.list().iter().all(|a| !a.installed));
        for (id, at, size) in [("whisper-fast", r"speech\ggml-base-q5_1.bin", 59_707_625), ("whisper-accurate", r"speech\ggml-large-v3-turbo-q5_0.bin", 574_041_195), ("vocals-ai", r"vocals\UVR-MDX-NET-Inst_HQ_4.onnx", 59_074_650), ("bg-remover", r"photos\silueta.onnx", 44_173_029)] {
            let p = d.path().join(at);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            // As long as the real one, without writing it.
            std::fs::File::create(&p).unwrap().set_len(1000).unwrap();
            let of = |s: &Shelf| s.list().into_iter().find(|a| a.id == id).unwrap();
            let a = of(&s);
            assert!(a.installed && a.damaged && a.bytes == 1000 && a.size == size, "{id}");
            assert_eq!(a.legacy_path.as_deref(), p.parent());
            // Somebody picked a folder, and this one wasn't moved for whatever reason.
            assert!(of(&Shelf { own: Some(d.path().join("else")), ..s.clone() }).installed);
        }
        assert_eq!(s.list().iter().filter(|a| a.installed).count(), 4);
        // New ones go where an older Decant looks for them too.
        assert_eq!(s.home(&ADDONS[0]), d.path().join("speech"));
        assert_eq!(s.home(ADDONS.last().unwrap()), d.path().join(r"addons\onnx-directml"));
        let own = Shelf { own: Some(r"D:\DecantAddons".into()), ..s };
        assert_eq!(own.home(&ADDONS[0]), Path::new(r"D:\DecantAddons\speech"));
    }

    #[test]
    fn a_part_has_the_same_name_every_time() {
        let s = Shelf { all: ADDONS, local: r"C:\d".into(), own: None };
        assert_eq!(s.part(&ADDONS[1], 0), Path::new(r"C:\d\addons\.partial\whisper-accurate.part"));
        assert_eq!(Shelf { own: Some(r"D:\a".into()), ..s }.part(&ADDONS[1], 1), Path::new(r"D:\a\.partial\whisper-accurate.1.part"));
    }

    #[test]
    fn one_wrong_byte_is_found_and_put_right() {
        let d = tempfile::tempdir().unwrap();
        let s = shelf(d.path());
        assert!(s.verify("old").unwrap_err().contains("isn't installed"));
        let fetched = Cell::new(0);
        let get = |w: &Want, p: &Path, t: &Path, c: &Ctx| { fetched.set(fetched.get() + 1); arrives(w, p, t, c) };
        s.install_from("old", &Ctx::silent(), get).unwrap();
        assert!(s.verify("old").unwrap());
        let at = d.path().join(r"old\old.bin");
        std::fs::write(&at, b"old mOdel").unwrap();
        assert!(!s.verify("old").unwrap() && !s.list()[0].damaged, "the same length, so only a closer look finds it");
        s.install_from("old", &Ctx::silent(), get).unwrap();
        assert!(s.verify("old").unwrap() && std::fs::read(&at).unwrap() == b"old model");
        // Nothing wrong, nothing fetched.
        s.install_from("old", &Ctx::silent(), get).unwrap();
        assert_eq!(fetched.get(), 2);
        assert_eq!(std::fs::read_to_string(d.path().join(r"addons\licenses\old.txt")).unwrap(), "a licence");
    }

    #[test]
    fn what_it_needs_comes_along_and_is_offered_back() {
        let d = tempfile::tempdir().unwrap();
        let s = shelf(d.path());
        let far = std::sync::Arc::new(Mutex::new(vec![]));
        let ctx = Ctx::new(Default::default(), { let far = far.clone(); move |p, _| far.lock().unwrap().push(p.unwrap()) });
        s.install_from("one", &ctx, |w, p, t, c| { c.progress(0.0, ""); c.progress(1.0, ""); arrives(w, p, t, c) }).unwrap();
        s.install_from("two", &Ctx::silent(), arrives).unwrap();
        let far = far.lock().unwrap().clone();
        assert!(far.len() == 4 && far.is_sorted() && far[3] == 1.0, "one jar for both: {far:?}");
        assert_eq!(s.list()[3].dependents, ["one", "two"]);
        // Two others would stop working, so that takes more than a click.
        assert!(s.remove("engine", false, free).is_err() && s.list()[3].installed);
        assert_eq!(s.remove("one", false, free).unwrap(), Removed { unused: vec![] });
        assert_eq!(s.remove("two", false, free).unwrap(), Removed { unused: vec!["engine"] });
        assert_eq!(s.remove("engine", false, free).unwrap(), Removed { unused: vec![] });
        assert!(files(d.path()).is_empty() && !d.path().join("addons").join("licenses").exists());
        s.install_from("one", &Ctx::silent(), arrives).unwrap();
        s.remove("engine", true, free).unwrap();
        assert!(s.list()[1].installed && !s.list()[3].installed);
    }

    /// Windows doesn't delete a file somebody has open, which is what a model that's loaded is.
    #[test]
    fn a_model_is_let_go_of_before_it_is_deleted() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = tempfile::tempdir().unwrap();
        let s = shelf(d.path());
        s.install_from("old", &Ctx::silent(), arrives).unwrap();
        std::fs::create_dir_all(d.path().join(r"addons\.partial")).unwrap();
        std::fs::write(d.path().join(r"addons\.partial\old.part"), b"half").unwrap();
        let open = Cell::new(Some(std::fs::File::options().read(true).share_mode(1).open(d.path().join(r"old\old.bin")).unwrap()));
        assert!(s.remove("old", false, |_| Err("in use".into())).is_err());
        assert!(s.list()[0].installed, "one that's busy stays");
        s.remove("old", false, |_| { drop(open.take()); free("") }).unwrap();
        assert!(files(d.path()).is_empty(), "the unfinished download goes too: {:?}", files(d.path()));
    }

    #[test]
    fn only_finished_add_ons_count() {
        let d = tempfile::tempdir().unwrap();
        let s = shelf(d.path());
        assert!(s.install_from("one", &Ctx::silent(), |w, p, t, c| if t.ends_with("one.bin") { std::fs::create_dir_all(p.parent().unwrap()).unwrap(); std::fs::write(p, b"mod").unwrap(); Err(crate::proc::CANCELLED.into()) } else { arrives(w, p, t, c) }).is_err());
        let l = s.list();
        assert!(!l[1].installed && l[1].partial == 3 && l[3].installed);
    }

    #[test]
    fn everything_moves_or_nothing_does() {
        let d = tempfile::tempdir().unwrap();
        let s = Shelf { local: d.path().join("app"), ..shelf(d.path()) };
        for id in ["old", "one"] { s.install_from(id, &Ctx::silent(), arrives).unwrap(); }
        std::fs::create_dir_all(s.bits()).unwrap();
        std::fs::write(s.part(&s.all[2], 0), b"half").unwrap();
        let before = files(d.path());
        let to = Shelf { own: Some(d.path().join("new")), ..s.clone() };
        std::fs::create_dir_all(d.path().join("new")).unwrap();
        // It can't be written down, so it didn't happen.
        assert_eq!(s.move_to(&to, &Ctx::silent(), || Err("no".into())).unwrap_err(), "no");
        assert_eq!(files(d.path()), before);
        assert_eq!(std::fs::read_dir(d.path().join("new")).unwrap().count(), 0, "no empty folders either");
        // Nor over a file that isn't Decant's.
        std::fs::create_dir_all(d.path().join(r"new\one")).unwrap();
        std::fs::write(d.path().join(r"new\one\one.bin"), b"somebody's").unwrap();
        assert!(s.move_to(&to, &Ctx::silent(), || Ok(())).unwrap_err().contains("different file"));
        std::fs::remove_dir_all(d.path().join(r"new\one")).unwrap();
        assert_eq!(files(d.path()), before);
        let stopped = Ctx::silent();
        stopped.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(s.move_to(&to, &stopped, || Ok(())).is_err() && files(d.path()) == before);

        assert_eq!(s.move_to(&to, &Ctx::silent(), || Ok(())).unwrap(), 0);
        assert_eq!(files(d.path()), ["new/.partial/two.part", "new/engine/engine.dll", "new/licenses/engine.txt", "new/licenses/old.txt", "new/licenses/one.txt", "new/old/old.bin", "new/one/one.bin"]);
        assert!(to.verify("old").unwrap() && to.list()[0].legacy_path.is_none());
        // And home again, to where an older Decant finds it.
        to.move_to(&s, &Ctx::silent(), || Ok(())).unwrap();
        assert_eq!(files(d.path()), before);
    }
    /// From one drive to another it's a copy, which is checked before the old one goes.
    #[test]
    fn a_file_that_is_there_already_is_used() {
        let d = tempfile::tempdir().unwrap();
        let (a, b) = (d.path().join("a.bin"), d.path().join("b.bin"));
        for p in [&a, &b] { std::fs::write(p, b"same").unwrap(); }
        assert!(matches!(carry(&a, &b, |_| {}, &Ctx::silent()), Ok(How::Had)));
        std::fs::write(&b, b"diff").unwrap();
        assert!(carry(&a, &b, |_| {}, &Ctx::silent()).is_err() && a.exists());
    }
    #[test]
    fn a_copy_is_whole_or_not_there() {
        let d = tempfile::tempdir().unwrap();
        let (a, b) = (d.path().join("a.bin"), d.path().join("b.bin"));
        std::fs::write(&a, vec![5; 3 << 20]).unwrap();
        let (ctx, far) = (Ctx::silent(), Cell::new(0));
        assert!(copy(&a, &b, |_| ctx.cancel.store(true, std::sync::atomic::Ordering::Relaxed), &ctx).is_err());
        assert_eq!(files(d.path()), ["a.bin"], "cancelled in the middle");
        copy(&a, &b, |n| far.set(n), &Ctx::silent()).unwrap();
        assert!(far.get() == 3 << 20 && std::fs::read(&a).unwrap() == std::fs::read(&b).unwrap());
        assert!(copy(&a, &b, |_| {}, &Ctx::silent()).is_err(), "never over another file");
    }
    /// DECANT_OTHER_DRIVE is an empty folder on a drive the temporary one isn't on.
    #[test]
    #[ignore = "needs two drives"]
    fn it_moves_to_another_drive() {
        let d = tempfile::tempdir().unwrap();
        let s = Shelf { local: d.path().join("app"), ..shelf(d.path()) };
        for id in ["old", "one"] { s.install_from(id, &Ctx::silent(), arrives).unwrap(); }
        let before = files(d.path());
        let there = PathBuf::from(std::env::var_os("DECANT_OTHER_DRIVE").unwrap());
        let to = Shelf { own: Some(there.clone()), ..s.clone() };
        assert!(s.move_to(&to, &Ctx::silent(), || Err("no".into())).is_err() && files(d.path()) == before && files(&there).is_empty());
        assert_eq!(s.move_to(&to, &Ctx::silent(), || Ok(())).unwrap(), 0);
        assert!(files(d.path()).is_empty() && files(&there).len() == 6 && to.verify("one").unwrap());
        to.move_to(&s, &Ctx::silent(), || Ok(())).unwrap();
        assert!(files(d.path()) == before && files(&there).is_empty());
    }

    #[test]
    fn a_folder_in_use_gets_one_inside() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(settle_in(d.path(), few()), d.path());
        std::fs::create_dir(d.path().join("old")).unwrap();
        assert_eq!(settle_in(d.path(), few()), d.path(), "what's in it is Decant's");
        std::fs::write(d.path().join("letter.docx"), b"").unwrap();
        assert_eq!(settle_in(d.path(), few()), d.path().join("DecantAddons"));
        assert_eq!(settle_in(Path::new(r"Q:\"), few()), Path::new(r"Q:\DecantAddons"));
        assert_eq!(settle_in(Path::new(r"Q:\DecantAddons"), few()), Path::new(r"Q:\DecantAddons"));
    }

    fn zip(at: &Path, files: &[(&str, &[u8])]) {
        let mut z = zip::ZipWriter::new(std::fs::File::create(at).unwrap());
        for (n, b) in files { z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(b).unwrap(); }
        z.finish().unwrap();
    }
    #[test]
    fn nothing_is_unpacked_outside_its_folder() {
        for ok in ["a.dll", "lib/x64/a.dll", "lib/", "[Content_Types].xml", "_rels/.rels", "a..b"] { assert!(inside(ok), "{ok}"); }
        for no in ["../evil.dll", "lib/../../evil.dll", "/evil.dll", "//server/evil.dll", r"..\evil.dll", r"lib\..\..\evil.dll", r"\evil.dll", r"C:\evil.dll", "C:/evil.dll", "C:evil.dll", "a.dll:hidden", "lib//a.dll", "./a.dll", "..", ".. /evil.dll", "", "/", "a\0b"] { assert!(!inside(no), "{no}"); }
        let d = tempfile::tempdir().unwrap();
        let (beside, to, at) = (d.path().join("deep").join("bits"), d.path().join("deep").join("out"), d.path().join("a.zip"));
        std::fs::create_dir_all(&beside).unwrap();
        let list = [Extract { from: "lib/a.dll", to: "a.dll", size: 4, sha256: hex(b"good") }];
        for evil in ["../evil.dll", "../../evil.dll", "/evil.dll", r"..\..\evil.dll", "C:/evil.dll"] {
            zip(&at, &[("lib/a.dll", b"good"), (evil, b"evil")]);
            assert!(unpack(&at, &list, &beside, &to).unwrap_err().contains("outside its own folder"), "{evil}");
        }
        assert_eq!(files(d.path()), ["a.zip"]);
        // Nor is one that's listed but isn't what it should be, or is missing.
        for wrong in [&b"evil"[..], b"good and then some", b"goo"] { zip(&at, &[("lib/a.dll", wrong)]); assert!(unpack(&at, &list, &beside, &to).is_err()); }
        zip(&at, &[("a.dll", b"good")]);
        assert!(unpack(&at, &list, &beside, &to).is_err());
        assert!(!to.exists());
        zip(&at, &[("lib/a.dll", b"good"), ("lib/b.dll", b"more")]);
        unpack(&at, &list, &beside, &to).unwrap();
        assert_eq!(files(d.path()), ["a.zip", "deep/out/a.dll"], "only what was asked for");
    }

    /// Fetches 12 MB from NuGet, so it only runs when asked.
    #[test]
    #[ignore = "needs the internet"]
    fn what_is_listed_is_what_arrives() {
        let d = tempfile::tempdir().unwrap();
        let s = Shelf { all: ADDONS, local: d.path().to_path_buf(), own: None };
        for id in ["whisper-vulkan", "privacy-blur", "silero-vad", "voice-denoise", "bg-remover-hd", "ocr-offline", "upscaler", "slowmo-ai", "magic-eraser", "translate-en-es", "translate-en-fr", "translate-en-de", "voiceover"] {
            s.install(id, &Ctx::silent()).unwrap();
            assert!(s.verify(id).unwrap(), "{id}");
            println!("{id}: {} bytes", s.list().into_iter().find(|a| a.id == id).unwrap().bytes);
        }
        for (id, ask) in [("whisper-vulkan", "--help"), ("voice-denoise", "--version")] {
            let a = spec(ADDONS, id).unwrap();
            let exe = s.home(a).join(a.pieces()[0].name);
            assert!(crate::proc::beside_tools(exe).arg(ask).status().unwrap().success(), "{id}");
        }
    }
    #[test]
    #[ignore = "needs the internet"]
    fn the_runtime_is_fetched_and_starts() {
        let d = tempfile::tempdir().unwrap();
        let s = Shelf { all: ADDONS, local: d.path().to_path_buf(), own: None };
        s.install("onnx-directml", &Ctx::silent()).unwrap();
        assert!(s.verify("onnx-directml").unwrap());
        assert_eq!(files(d.path()), ["addons/licenses/onnx-directml.txt", "addons/onnx-directml/ThirdPartyNotices.txt", "addons/onnx-directml/onnxruntime.dll", "addons/onnx-directml/onnxruntime_providers_shared.dll"]);
        use windows::core::{s, HSTRING};
        use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
        // Left open until the test ends, so the folder may stay behind.
        let dll = unsafe { LoadLibraryW(&HSTRING::from(s.home(ADDONS.last().unwrap()).join("onnxruntime.dll").as_path())) }.unwrap();
        assert!(unsafe { GetProcAddress(dll, s!("OrtGetApiBase")) }.is_some());
        unsafe { let _ = windows::Win32::Foundation::FreeLibrary(dll); }
    }
}
