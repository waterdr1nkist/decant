import { LOOKS, type LookId } from '../look/looks'
import type { Capture, Rule } from './api'

export type Tool = 'convert' | 'download' | 'compress' | 'video' | 'sound' | 'photo' | 'pdf' | 'record' | 'clean' | 'rename' | 'history'
export const TOOLS: Tool[] = ['convert', 'download', 'compress', 'video', 'sound', 'photo', 'pdf', 'record', 'clean', 'rename', 'history']

export type Preset = { name: string; mode: 'size' | 'quality'; mb: number; quality: number; maxHeight: number; hevc: boolean }
const preset = (name: string, p: Partial<Preset>): Preset => ({ name, mode: 'size', mb: 25, quality: 50, maxHeight: 0, hevc: false, ...p })

/** h is the glass, h2 the light coming through it, c how strong the colour is, pour the liquid. In the order of the colour wheel, so neighbours differ least. */
export const GLASS = {
  bottle: { name: 'Bottle', h: 158, h2: 132, c: 1.1, pour: '#f0a81e' },
  seaglass: { name: 'Sea glass', h: 186, h2: 165, c: 0.95, pour: '#ff8f85' },
  lagoon: { name: 'Lagoon', h: 224, h2: 200, c: 1.15, pour: '#ffd152' },
  cobalt: { name: 'Cobalt', h: 263, h2: 242, c: 1.9, pour: '#ff8f66' },
  amethyst: { name: 'Amethyst', h: 297, h2: 278, c: 1.75, pour: '#c3df62' },
  damson: { name: 'Damson', h: 336, h2: 325, c: 1.5, pour: '#86dfb4' },
  claret: { name: 'Claret', h: 14, h2: 352, c: 1.6, pour: '#f6b48f' },
  copper: { name: 'Copper', h: 40, h2: 58, c: 1.35, pour: '#74c7ec' },
  tonic: { name: 'Tonic', h: 66, h2: 84, c: 1, pour: '#3fbfa3' },
  olive: { name: 'Olive', h: 116, h2: 98, c: 1, pour: '#b9a0f5' },
  smoke: { name: 'Smoke', h: 255, h2: 255, c: 0.14, pour: '#5b9dff' },
  porcelain: { name: 'Porcelain', h: 62, h2: 40, c: 0.26, pour: '#e8638c' },
} as const
export type Glass = keyof typeof GLASS
/** Made for a black screen, so they only apply in OLED mode. */
export const OLED = {
  noir: { name: 'Noir', h: 260, h2: 260, c: 0, pour: '#f1f1ee' },
  neon: { name: 'Neon', h: 196, h2: 196, c: 1.7, pour: '#ff4fa0' },
} as const
export type Mode = 'system' | 'light' | 'slate' | 'dark' | 'oled'

const defaults = {
  /** Goes up when saved settings need a one-time change. See load(). */
  rev: 2,
  mode: 'system' as Mode,
  glass: 'bottle' as Glass,
  /** Replaces the glass while the mode is OLED. The glass is kept for when it isn't. */
  oled: null as keyof typeof OLED | null,
  /** null follows the theme. */
  pour: null as string | null,
  round: 10,
  spacing: 'cosy' as 'cosy' | 'compact',
  text: 14,
  motion: true,
  effects: true,
  slim: false,
  /** What the app is made of: materials, icons, jars, sounds and movement. See src/look/looks.ts. */
  look: 'glass' as LookId,
  sounds: false,
  volume: 70,
  previews: true,
  order: [...TOOLS] as Tool[],
  hidden: [] as Tool[],
  start: 'last' as 'last' | Tool,
  last: 'convert' as Tool,
  /** null saves next to the original. */
  convertDir: null as string | null,
  compressDir: null as string | null,
  videoDir: null as string | null,
  soundDir: null as string | null,
  photoDir: null as string | null,
  cleanDir: null as string | null,
  /** null is Decant in the Videos folder. */
  recordDir: null as string | null,
  /** null is the Windows Downloads folder. */
  downloadDir: null as string | null,
  parallel: 2,
  imageQuality: 88,
  targets: {} as Record<string, string>,
  download: { type: 'video' as 'video' | 'mp3' | 'm4a', height: 1080, subtitles: false },
  compress: { mode: 'size' as 'size' | 'quality', mb: 25, quality: 50, hevc: false, maxHeight: 0, gpu: true },
  presets: [
    preset('Discord clip', { mb: 20 }), preset('WhatsApp', { mb: 64 }), preset('Email', { mb: 18 }),
    preset('Website photo', { mode: 'quality', quality: 60, maxHeight: 1080 }),
  ],
  photo: { longest: 0, marked: false, mark: { text: '', place: 'br', size: 5, strength: 70 }, back: 'keep' as 'keep' | 'clear' | 'colour' | 'blur', colour: '#ffffff', target: 'same' },
  sound: { fadeIn: 0, fadeOut: 0, even: false, target: 'mp3' },
  rename: { pattern: '{name}', find: '', replace: '', case: '', start: 1, digits: 0 } as Rule,
  record: {
    source: { kind: 'screen', id: '' }, area: null, fps: 60, maxHeight: 0, quality: 1, hevc: false, cursor: true, sound: true, gameOnly: false,
    mic: false, micDevice: '', micVolume: 100,
  } as Capture,
  /** Minimises Decant while it records. */
  recordHide: true,
  /** `then` is a preset's name: a small copy is made of every clip. */
  clips: { on: false, screen: '', seconds: 30, onDisk: false, gamesOnly: false, gameSound: false, then: '' },
  keys: { save: 'Ctrl+F10', record: 'Ctrl+F9' },
  /** Keeps a list of what Decant has made, on this PC only. */
  remember: true,
  speech: 'fast' as 'fast' | 'accurate',
  /** `then` is a format to convert to, or "preset:" and a preset's name. */
  watch: { on: false, dir: null as string | null, then: 'jpg' },
  clipboard: false,
  checkUpdates: true,
  signature: null as string | null,
}
export type Settings = typeof defaults
const KEY = 'decant.settings'

/** Saved values, as long as they're the same kind of thing as the default. One bad value costs that one setting, not all of them. */
function sane<T extends object>(fresh: T, saved: unknown): T {
  if (saved === null || typeof saved !== 'object' || Array.isArray(saved)) return fresh
  const out = { ...fresh } as Record<string, unknown>
  for (const [k, v] of Object.entries(saved)) {
    const d = (fresh as Record<string, unknown>)[k]
    if (d === undefined || d === null) out[k] = v
    else if (v === null || typeof v !== typeof d || Array.isArray(v) !== Array.isArray(d)) continue
    else out[k] = typeof d === 'object' && !Array.isArray(d) ? sane(d, v) : v
  }
  return out as T
}
function load(): Settings {
  const fresh = structuredClone(defaults)
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? '{}')
    const s = sane(fresh, saved)
    s.hidden = s.hidden.filter((t) => TOOLS.includes(t))
    s.presets = s.presets.filter((p) => p && typeof p.name === 'string' && typeof p.mb === 'number')
    if (!TOOLS.includes(s.last)) s.last = 'convert'
    if (s.start !== 'last' && !TOOLS.includes(s.start)) s.start = 'last'
    if (!['system', 'light', 'slate', 'dark', 'oled'].includes(s.mode)) s.mode = 'system'
    if (typeof s.pour !== 'string' || !/^#[0-9a-f]{6}$/i.test(s.pour)) s.pour = null
    // A window from last time is long gone, and so is what an area was drawn on.
    if (s.record.source.kind === 'window') Object.assign(s.record, { source: fresh.record.source, area: null })
    // Tools added in a later version still have to show up for people with saved settings.
    const kept = s.order.filter((t) => TOOLS.includes(t))
    const moved = kept.some((t, i) => i > 0 && TOOLS.indexOf(t) < TOOLS.indexOf(kept[i - 1]))
    s.order = moved ? [...kept, ...TOOLS.filter((t) => !kept.includes(t))] : [...TOOLS]
    // Discord raised its free limit from 10 to 20 MB in August 2026.
    if (!saved.rev) {
      const old = s.presets.find((p) => p.name === 'Discord clip' && p.mode === 'size' && p.mb === 10)
      if (old) {
        old.mb = 20
        if (s.compress.mode === 'size' && s.compress.mb === 10) s.compress.mb = 20
      }
    }
    // WhatsApp takes 64 MB, and mail grows attachments by a third on the way, so 18 MB is what fits under 25.
    if (!(saved.rev >= 2)) {
      for (const p of s.presets) if (p.name === 'WhatsApp' && p.mb === 16) p.mb = 64; else if (p.name === 'Email' && p.mb === 25) p.mb = 18
      s.rev = 2
    }
    if (!Object.hasOwn(LOOKS, s.look)) s.look = 'glass'
    if (!(s.glass in GLASS)) s.glass = 'bottle'
    if (s.oled && !(s.oled in OLED)) s.oled = null
    return s
  } catch {
    return fresh
  }
}

export const settings = $state<Settings>(load())
export const save = () => localStorage.setItem(KEY, JSON.stringify(settings))

export function resetLook() {
  const { look, mode, glass, oled, pour, round, spacing, text, motion, effects, slim, sounds, volume, previews } = structuredClone(defaults)
  Object.assign(settings, { look, mode, glass, oled, pour, round, spacing, text, motion, effects, slim, sounds, volume, previews })
}

export const compressWith = (p: Omit<Preset, 'name'>, gpu: boolean) =>
  ({ targetMb: p.mode === 'size' ? p.mb : null, quality: p.quality, hevc: p.hevc, maxHeight: p.maxHeight || null, gpu })

export const theme = () => (settings.mode === 'oled' && settings.oled ? OLED[settings.oled] : GLASS[settings.glass])
export const pourColour = () => settings.pour ?? theme().pour

function luminance(hex: string) {
  const n = parseInt(hex.slice(1), 16)
  const [r, g, b] = [n >> 16, (n >> 8) & 255, n & 255].map((v) => {
    const s = v / 255
    return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4
  })
  return 0.2126 * r + 0.7152 * g + 0.0722 * b
}

export function applyLook(systemDark: boolean, systemSolid: boolean, systemStill: boolean) {
  const root = document.documentElement
  const glass = theme()
  const pour = pourColour()
  const l = luminance(pour)
  const darkText = (l + 0.05) / 0.055 > 1.05 / (l + 0.05)
  const tone = settings.mode === 'system' ? (systemDark ? 'dark' : 'light') : settings.mode
  // Slate and OLED are both dark, with their own greys on top.
  root.dataset.mode = tone === 'light' ? 'light' : 'dark'
  root.dataset.tone = tone
  root.dataset.look = settings.look
  root.toggleAttribute('data-still', systemStill || !settings.motion)
  root.toggleAttribute('data-solid', systemSolid || !settings.effects)
  const vars = {
    '--h': glass.h, '--h2': glass.h2, '--c': glass.c, '--pour': pour,
    '--on-pour': darkText ? '#17120a' : '#ffffff',
    // The sheen always moves away from the text colour, so it can only add contrast.
    '--gloss': darkText ? 'linear-gradient(oklch(1 0 0 / 0.3), transparent 60%)' : 'linear-gradient(transparent 40%, oklch(0 0 0 / 0.16))',
    '--round': `${settings.round}px`, '--gap': settings.spacing === 'compact' ? 0.65 : 1, '--text': `${settings.text}px`,
  }
  for (const [k, v] of Object.entries(vars)) root.style.setProperty(k, String(v))
}
