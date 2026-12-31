import { invoke } from '@tauri-apps/api/core'

export type Kind = 'image' | 'audio' | 'video' | 'sheet' | 'subtitle' | 'document' | 'slides' | 'pdf'
export type FileInfo = { path: string; name: string; size: number; kind: Kind | null; targets: string[]; problem: string | null }
export type Work =
  | { kind: 'convert'; src: string; target: string; quality: number; model: string }
  | { kind: 'compress'; src: string; options: { targetMb: number | null; quality: number; hevc: boolean; maxHeight: number | null; gpu: boolean } }
  | { kind: 'download'; options: { url: string; audio: string | null; maxHeight: number | null; subtitles: boolean; part: [number, number] | null } }
  | { kind: 'album'; srcs: string[] }
  | { kind: 'video'; clips: { src: string; start: number; end: number; crop: Area | null }[]; gpu: boolean }
  | { kind: 'update' }
export type JobUpdate =
  | { state: 'running'; id: string; progress: number | null; text: string }
  | { state: 'done'; id: string; outputs: string[]; note: string; before: number | null; after: number | null }
  | { state: 'failed'; id: string; message: string }
  | { state: 'cancelled'; id: string }
export type Entry = { url: string; title: string; duration: number | null; thumbnail: string | null }
export type Found = { title: string; channel: string; playlist: boolean; heights: number[]; entries: Entry[] }
export type About = { version: string; downloader: string; gpu: boolean; downloads: string | null; inputs: string[]; videos: string[]; shrinkable: string[]; fonts: string[] }

export type Area = { x: number; y: number; w: number; h: number }
export type Style = { font: string; size: number; color: string; bold: boolean; italic: boolean }
export type Item =
  | { type: 'text'; ids: number[]; area: Area; text: string; style: Style }
  | { type: 'image' | 'shape'; ids: number[]; area: Area }
  | { type: 'field'; id: number; area: Area; value: string }
  | { type: 'check'; id: number; area: Area; checked: boolean; radio: boolean }
  | { type: 'choice'; id: number; area: Area; value: string; options: string[] }
export type Doc = { path: string; name: string; pages: { key: number; w: number; h: number }[]; canUndo: boolean; canRedo: boolean; dirty: boolean; locked: boolean }
export type MediaInfo = { duration: number; width: number; height: number; fps: number; video: string; audio: string }
export type SpeechModel = { id: 'fast' | 'accurate'; mb: number; ready: boolean }
export type Edit = { op: string; [k: string]: unknown }

/** Files opened from outside, and the tool chosen for them if there was one. */
export type Opened = { tool: 'convert' | 'compress' | 'video' | 'pdf' | null; paths: string[] }

export const api = {
  startJob: (id: string, work: Work, outDir: string | null) => invoke('start_job', { id, work, outDir }),
  cancelJob: (id: string) => invoke('cancel_job', { id }),
  inspect: (paths: string[]) => invoke<FileInfo[]>('inspect', { paths }),
  lookUp: (id: string, url: string, wholePlaylist: boolean) => invoke<Found>('look_up', { id, url, wholePlaylist }),
  about: () => invoke<About>('about'),
  updateDownloader: () => invoke<string>('update_downloader'),
  reveal: (path: string) => invoke('reveal', { path }),
  takeOpened: () => invoke<Opened[]>('take_opened'),
  menuShown: () => invoke<boolean>('menu_shown'),
  showMenu: (on: boolean) => invoke('show_menu', { on }),
  probeMedia: (path: string) => invoke<MediaInfo>('probe_media', { path }),
  allowPreview: (path: string) => invoke('allow_preview', { path }),
  videoFrame: (path: string, at: number) => invoke<ArrayBuffer>('video_frame', { path, at }),
  videoStrip: (path: string, seconds: number) => invoke<ArrayBuffer>('video_strip', { path, seconds }),
  speechModels: () => invoke<SpeechModel[]>('speech_models'),
  forgetSpeechModel: (id: string) => invoke('forget_speech_model', { id }),
  watchFolder: (dir: string | null) => invoke('watch_folder', { dir }),
  watchClipboard: (on: boolean) => invoke('watch_clipboard', { on }),
  checkUpdate: () => invoke<{ version: string } | null>('check_update'),
  installUpdate: () => invoke('install_update'),
  openPage: (path: string) => invoke('open_page', { path }),
  /** The hairline Windows draws round the window. null leaves it to Windows. */
  windowEdge: (colour: number[] | null) => invoke('window_edge', { colour }),
  /** Where the page's maximise button is, in real pixels, so Windows can offer its snap layouts there. */
  coverMaximise: (area: number[] | null) => invoke('cover_maximise', { area }),
  thumbnail: (path: string) => invoke<ArrayBuffer>('thumbnail', { path }),
  openFile: (path: string) => invoke('open_file', { path }),
  copiedFiles: () => invoke<string[]>('copied_files'),
  pdf: {
    open: (path: string, password: string | null = null) => invoke<Doc>('pdf_open', { path, password }),
    close: () => invoke('pdf_close'),
    render: (page: number, width: number) => invoke<ArrayBuffer>('pdf_render', { page, width }),
    items: (page: number) => invoke<Item[]>('pdf_items', { page }),
    edit: (edit: Edit) => invoke<Doc>('pdf_edit', { edit }),
    undo: () => invoke<Doc>('pdf_undo'),
    redo: () => invoke<Doc>('pdf_redo'),
    save: (path: string) => invoke<Doc>('pdf_save', { path }),
    lock: (password: string | null) => invoke<Doc>('pdf_lock', { password }),
    readScans: () => invoke<Doc>('pdf_read_scans'),
    extract: (pages: number[], path: string) => invoke('pdf_extract', { pages, path }),
    split: (dir: string) => invoke<string[]>('pdf_split', { dir }),
  },
}

export function size(n: number) {
  const units = ['B', 'KB', 'MB', 'GB']
  let i = 0
  while (n >= 1024 && i < 3) { n /= 1024; i++ }
  return `${i < 2 || n >= 100 ? Math.round(n) : n.toFixed(1)} ${units[i]}`
}
export function clock(s: number | null) {
  if (!s) return ''
  const t = Math.round(s), h = Math.floor(t / 3600), m = Math.floor(t / 60) % 60
  return `${h ? `${h}:${String(m).padStart(2, '0')}` : m}:${String(t % 60).padStart(2, '0')}`
}
export const folderName = (p: string) => p.replace(/[\\/]+$/, '').split(/[\\/]/).pop() || p
/** To a tenth of a second, for cutting: 1:02.5 */
export function precise(s: number) {
  const t = Math.round(s * 10), h = Math.floor(t / 36000), m = Math.floor(t / 600) % 60, r = (t % 600) / 10
  return `${h ? `${h}:${String(m).padStart(2, '0')}` : m}:${r.toFixed(1).padStart(4, '0')}`
}
/** Reads 75, 1:15 or 1:02:03.5 as seconds. */
export function parseTime(text: string): number | null {
  const parts = text.trim().split(':')
  if (parts.length > 3 || !parts.every((p) => /^\d+(\.\d+)?$/.test(p))) return null
  return parts.reduce((t, p) => t * 60 + Number(p), 0)
}
