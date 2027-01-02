// Other words people might type for the same thing. Only ever matched, never shown, so they aren't translated.

/** The settings, by the words beside each one: which tab it's on, other words for it, and the one to go to while it isn't there. */
export type Tab = 'look' | 'tools' | 'files' | 'auto' | 'addons' | 'about'
export const SETTINGS: [name: string, tab: Tab, also: string, near?: string][] = [
  ['Language', 'look', 'translate english'], ['Style', 'look', 'look design skin pack decant-look import download get more base full world'], ['Mode', 'look', 'dark light night'], ['Contrast', 'look', 'readable stronger text edges accessibility'], ['Theme', 'look', 'colour color'], ['Accent colour', 'look', 'color pour highlight'], ['App icon', 'look', 'logo taskbar'],
  ['Corner rounding', 'look', 'radius square'], ['Text size', 'look', 'font bigger zoom scale'], ['Spacing', 'look', 'compact density'], ['Icon-only sidebar', 'look', 'slim narrow'], ['Thumbnails', 'look', 'previews'], ['Open on the other display', 'look', 'monitor screen game'],
  ['Animation effects', 'look', 'motion'], ['Transparency effects', 'look', 'glass blur'], ['Moving scenery', 'look', 'background style petals fish snow fire', 'Style'], ['Start-up animation', 'look', 'splash intro'], ['Performance mode', 'look', 'slow fast lag gpu'],
  ['Sound effects', 'look', 'click volume'], ['Typing sounds', 'look', 'keyboard clicks', 'Sound effects'], ['Clip sound', 'look', 'capture noise'], ['Volume', 'look', 'loud quiet', 'Sound effects'], ['Reset appearance', 'look', 'default restore'],
  ['Tools', 'tools', 'hide show reorder order sidebar drag'], ['Start with', 'tools', 'open first'], ['Keyboard shortcuts', 'tools', 'keys hotkeys keybinds'], ['Start or stop recording', 'tools', 'shortcut key hotkey record'], ['Save clip', 'tools', 'shortcut key hotkey instant replay'], ['Mark moment', 'tools', 'shortcut key hotkey bookmark marker'],
  ['Converted', 'files', 'folder save'], ['Downloaded', 'files', 'folder save'], ['Compressed', 'files', 'folder save'], ['Edited videos', 'files', 'folder save'], ['Edited audio', 'files', 'folder save'], ['Edited photos', 'files', 'folder save'], ['Copies without metadata', 'files', 'folder save'], ['Recordings', 'files', 'folder save clips'],
  ['Image quality', 'files', 'jpg webp size'], ['Photo metadata', 'files', 'location gps exif'], ['Keep original dates', 'files', 'time created modified'], ['Right-click menu', 'files', 'explorer context open with'], ['Send to menu', 'files', 'explorer shortcut'], ['Save history', 'files', 'privacy list'], ['Save unfinished edits', 'files', 'draft restore'], ['Editing cache', 'files', 'clear space disk temporary working copies vocals'], ['Text recognition', 'files', 'ocr scan read picture text'], ['Files at once', 'files', 'parallel cpu'],
  ['Watch folders', 'auto', 'automatic folder rule'], ['Recipes', 'auto', 'steps chain workflow action combine import export share decant-recipe'], ['Detect copied links', 'auto', 'clipboard'], ['Receive from phone', 'auto', 'localsend airdrop lan wifi transfer nearby share mobile network'], ['Ask for a PIN', 'auto', 'receive code security'], ['Check for updates automatically', 'auto', 'new version'],
  ['Add-ons', 'addons', 'addons plugins extensions ai models downloads disk space'], ['Add-ons folder', 'addons', 'addons move location drive disk'],
  ['Updates', 'about', 'check new version'], ['Video downloader (yt-dlp)', 'about', 'update youtube version'], ['Setup and tour', 'about', 'help tutorial guide'],
]
/** Other words for each add-on, by its id. */
export const ADDON: Record<string, string> = {
  'whisper-fast': 'whisper speech to text subtitles captions transcribe', 'whisper-accurate': 'whisper speech to text subtitles captions transcribe', 'vocals-ai': 'vocals uvr mdx karaoke instrumental stems voice',
  'whisper-vulkan': 'gpu whisper vulkan speed up subtitles transcribe', 'voice-denoise': 'noise denoise deepfilternet hiss hum fan clean mic background noise', 'silero-vad': 'silence dead air pauses vad silero jump cut',
  'bg-remover': 'background silueta rembg cutout transparent', 'bg-remover-hd': 'isnet dis rembg hd cutout transparent hair fur', 'ocr-offline': 'ocr rapidocr paddleocr read text scan recognise recognize', 'privacy-blur': 'blur faces privacy censor pixelate yunet hide people', 'onnx-directml': 'onnx directml onnxruntime gpu',
  'upscaler': 'upscale enlarge bigger resize real-esrgan realesrgan super resolution sharpen 4k', 'slowmo-ai': 'slow motion slowmo rife interpolation 60 fps 120 fps smooth frames',
  'magic-eraser': 'erase remove object people lama inpaint inpainting clean up watermark retouch', 'translate-en-es': 'translate translator spanish español opus mt subtitles captions', 'translate-en-fr': 'translate translator french français opus mt subtitles captions', 'translate-en-de': 'translate translator german deutsch opus mt subtitles captions',
  'voiceover': 'voiceover text to speech tts kokoro narrate narration read aloud script voices',
}
export const ALSO = {
  addon: 'add-on addon plugin ai model install',
  draft: 'continue draft', record: 'start recording screen capture', clip: 'save clip instant replay', choose: 'choose files open browse', paste: 'paste files link', folder: 'open recordings folder clips', full: 'full screen', tour: 'setup tour help tutorial guide',
  preset: 'compress preset', recipe: 'recipe steps chain', mark: 'mark moment bookmark marker', mode: 'mode', look: 'style look', theme: 'theme colour color', black: 'theme colour color oled black', settings: 'settings options preferences', setting: 'setting', file: 'clip recording',
}
