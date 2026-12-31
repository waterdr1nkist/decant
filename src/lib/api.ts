import { invoke } from '@tauri-apps/api/core'

export type Kind = 'image' | 'audio' | 'video' | 'sheet' | 'subtitle' | 'document' | 'slides' | 'pdf'
export type FileInfo = { path: string; name: string; size: number; kind: Kind | null; targets: string[]; problem: string | null }
export type Work =
  | { kind: 'convert'; src: string; target: string; quality: number }
  | { kind: 'compress'; src: string; options: { targetMb: number | null; quality: number; hevc: boolean; maxHeight: number | null; gpu: boolean } }
  | { kind: 'download'; options: { url: string; audio: string | null; maxHeight: number | null; subtitles: boolean } }
export type JobUpdate =
  | { state: 'running'; id: string; progress: number | null; text: string }
  | { state: 'done'; id: string; outputs: string[]; note: string; before: number | null; after: number | null }
  | { state: 'failed'; id: string; message: string }
  | { state: 'cancelled'; id: string }
export type Entry = { url: string; title: string; duration: number | null; thumbnail: string | null }
export type Found = { title: string; channel: string; playlist: boolean; heights: number[]; entries: Entry[] }
export type About = { version: string; downloader: string; gpu: boolean; downloads: string | null; inputs: string[]; videos: string[]; fonts: string[] }

export type Area = { x: number; y: number; w: number; h: number }
export type Style = { font: string; size: number; color: string; bold: boolean; italic: boolean }
export type Item =
  | { type: 'text'; ids: number[]; area: Area; text: string; style: Style }
  | { type: 'image' | 'shape'; ids: number[]; area: Area }
  | { type: 'field'; id: number; area: Area; value: string }
  | { type: 'check'; id: number; area: Area; checked: boolean; radio: boolean }
  | { type: 'choice'; id: number; area: Area; value: string; options: string[] }
export type Doc = { path: string; name: string; pages: { key: number; w: number; h: number }[]; canUndo: boolean; canRedo: boolean; dirty: boolean }
export type Edit = { op: string; [k: string]: unknown }

/** Files opened from outside, and the tool chosen for them if there was one. */
export type Opened = { tool: 'convert' | 'compress' | 'pdf' | null; paths: string[] }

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
  pdf: {
    open: (path: string, password: string | null = null) => invoke<Doc>('pdf_open', { path, password }),
    close: () => invoke('pdf_close'),
    render: (page: number, width: number) => invoke<ArrayBuffer>('pdf_render', { page, width }),
    items: (page: number) => invoke<Item[]>('pdf_items', { page }),
    edit: (edit: Edit) => invoke<Doc>('pdf_edit', { edit }),
    undo: () => invoke<Doc>('pdf_undo'),
    redo: () => invoke<Doc>('pdf_redo'),
    save: (path: string) => invoke<Doc>('pdf_save', { path }),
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
