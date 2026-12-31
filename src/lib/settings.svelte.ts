export type Tool = 'convert' | 'download' | 'compress' | 'video' | 'pdf'
export const TOOLS: Tool[] = ['convert', 'download', 'compress', 'video', 'pdf']

export type Preset = { name: string; mode: 'size' | 'quality'; mb: number; quality: number; maxHeight: number; hevc: boolean }
const preset = (name: string, p: Partial<Preset>): Preset => ({ name, mode: 'size', mb: 25, quality: 50, maxHeight: 0, hevc: false, ...p })

export const GLASS = {
  bottle: { name: 'Bottle', h: 162, c: 1, pour: '#f0a81e' },
  cobalt: { name: 'Cobalt', h: 264, c: 1.7, pour: '#ff8f66' },
  claret: { name: 'Claret', h: 8, c: 1.45, pour: '#f3b391' },
  tonic: { name: 'Tonic', h: 58, c: 1.05, pour: '#3fbfa3' },
  smoke: { name: 'Smoke', h: 250, c: 0.12, pour: '#5b9dff' },
} as const
export type Glass = keyof typeof GLASS

const defaults = {
  /** Goes up when saved settings need a one-time change. See load(). */
  rev: 1,
  mode: 'system' as 'system' | 'light' | 'dark',
  glass: 'bottle' as Glass,
  /** null follows the glass preset. */
  pour: null as string | null,
  round: 10,
  spacing: 'cosy' as 'cosy' | 'compact',
  text: 14,
  motion: true,
  effects: true,
  slim: false,
  order: [...TOOLS] as Tool[],
  hidden: [] as Tool[],
  start: 'last' as 'last' | Tool,
  last: 'convert' as Tool,
  /** null saves next to the original. */
  convertDir: null as string | null,
  compressDir: null as string | null,
  videoDir: null as string | null,
  /** null is the Windows Downloads folder. */
  downloadDir: null as string | null,
  parallel: 2,
  imageQuality: 88,
  targets: {} as Record<string, string>,
  download: { type: 'video' as 'video' | 'mp3' | 'm4a', height: 1080, subtitles: false },
  compress: { mode: 'size' as 'size' | 'quality', mb: 25, quality: 50, hevc: false, maxHeight: 0, gpu: true },
  presets: [
    preset('Discord clip', { mb: 20 }), preset('WhatsApp', { mb: 16 }), preset('Email', { mb: 25 }),
    preset('Website photo', { mode: 'quality', quality: 60, maxHeight: 1080 }),
  ],
  speech: 'fast' as 'fast' | 'accurate',
  /** `then` is a format to convert to, or "preset:" and a preset's name. */
  watch: { on: false, dir: null as string | null, then: 'jpg' },
  clipboard: false,
  checkUpdates: true,
  signature: null as string | null,
}
export type Settings = typeof defaults
const KEY = 'decant.settings'

function load(): Settings {
  const fresh = structuredClone(defaults)
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? '{}')
    const s: Settings = { ...fresh, ...saved, download: { ...fresh.download, ...saved.download }, compress: { ...fresh.compress, ...saved.compress }, watch: { ...fresh.watch, ...saved.watch } }
    // Tools added in a later version still have to show up for people with saved settings.
    s.order = [...s.order.filter((t) => TOOLS.includes(t)), ...TOOLS.filter((t) => !s.order.includes(t))]
    // Discord raised its free limit from 10 to 20 MB in August 2026.
    if (!saved.rev) {
      const old = s.presets.find((p) => p.name === 'Discord clip' && p.mode === 'size' && p.mb === 10)
      if (old) {
        old.mb = 20
        if (s.compress.mode === 'size' && s.compress.mb === 10) s.compress.mb = 20
      }
      s.rev = 1
    }
    if (!(s.glass in GLASS)) s.glass = 'bottle'
    return s
  } catch {
    return fresh
  }
}

export const settings = $state<Settings>(load())
export const save = () => localStorage.setItem(KEY, JSON.stringify(settings))

export function resetLook() {
  const { mode, glass, pour, round, spacing, text, motion, effects, slim } = structuredClone(defaults)
  Object.assign(settings, { mode, glass, pour, round, spacing, text, motion, effects, slim })
}

export const compressWith = (p: Omit<Preset, 'name'>, gpu: boolean) =>
  ({ targetMb: p.mode === 'size' ? p.mb : null, quality: p.quality, hevc: p.hevc, maxHeight: p.maxHeight || null, gpu })

export const pourColour = () => settings.pour ?? GLASS[settings.glass].pour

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
  const glass = GLASS[settings.glass]
  const pour = pourColour()
  const l = luminance(pour)
  const darkText = (l + 0.05) / 0.055 > 1.05 / (l + 0.05)
  root.dataset.mode = settings.mode === 'system' ? (systemDark ? 'dark' : 'light') : settings.mode
  root.toggleAttribute('data-still', systemStill || !settings.motion)
  root.toggleAttribute('data-solid', systemSolid || !settings.effects)
  const vars = {
    '--h': glass.h, '--c': glass.c, '--pour': pour,
    '--on-pour': darkText ? '#17120a' : '#ffffff',
    // The sheen always moves away from the text colour, so it can only add contrast.
    '--gloss': darkText ? 'linear-gradient(oklch(1 0 0 / 0.3), transparent 60%)' : 'linear-gradient(transparent 40%, oklch(0 0 0 / 0.16))',
    '--round': `${settings.round}px`, '--gap': settings.spacing === 'compact' ? 0.65 : 1, '--text': `${settings.text}px`,
  }
  for (const [k, v] of Object.entries(vars)) root.style.setProperty(k, String(v))
}
