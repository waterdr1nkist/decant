import type { Language } from '../lang/index.svelte'
import { fonts } from '../look/fonts'
import { LOGOS } from '../look/logos'
import { ALL, LOOKS, type LookId } from '../look/looks'
import { kit } from '../look/worlds/kit.svelte'
import { WORLDS, isWorld } from '../look/worlds/worlds'
import { fit, hex } from '../look/colour'
import type { Paint } from '../look/logo'
import { LETTERS } from '../look/pack'
import { palette, WORN, type Palette, type Tone } from '../look/palette'
import { BLENDS, COLOURED, FOR_OLED, QUIET, RETIRED, THEMES, type ThemeId } from '../look/themes'
import { TILE_IDS, type TileId } from '../look/tiles'
import { worn as dressed } from '../look/worn.svelte'
import type { Capture, Cut, How, Rule } from './api'
import { CAPTURE, ordered, TOOLS, type Tool } from './order'
import { fromOne, rulesFrom, type WatchRule } from './rules'
import { recipesFrom, type Recipe } from './steps'

export { CAPTURE, TOOLS, type Tool, type Recipe, type WatchRule }

export type Preset = { name: string; mode: 'size' | 'quality'; mb: number; quality: number; maxHeight: number; hevc: boolean }
const preset = (name: string, p: Partial<Preset>): Preset => ({ name, mode: 'size', mb: 25, quality: 50, maxHeight: 0, hevc: false, ...p })

/** What the themes are called. Their colours are in src/look/themes.ts. */
const THEME_NAMES: Record<ThemeId, string> = {
  original: 'Original', clear: 'Clear', smoke: 'Smoke', porcelain: 'Porcelain', bottle: 'Bottle', seaglass: 'Sea glass', cobalt: 'Cobalt', amethyst: 'Amethyst',
  damson: 'Damson', claret: 'Claret', copper: 'Copper', tonic: 'Tonic', olive: 'Olive',
  aurora: 'Aurora', sunset: 'Sunset', tide: 'Tide', orchid: 'Orchid', noir: 'Noir', neon: 'Neon',
}
export type Glass = Exclude<ThemeId, 'noir' | 'neon'>
export type Oled = 'noir' | 'neon'
export const GLASSES = [...QUIET, ...COLOURED, ...BLENDS] as Glass[]
/** Made for a black screen, so they only apply in Onyx. */
export const OLEDS = FOR_OLED as Oled[]
export type Mode = 'system' | 'light' | 'slate' | 'dark' | 'oled'
export const MODES: [Mode, string][] = [['light', 'Light'], ['slate', 'Ash'], ['dark', 'Dark'], ['oled', 'Onyx'], ['system', 'Auto']]

const defaults = {
  /** Goes up when saved settings need a one-time change. See load(). */
  rev: 4,
  /** null follows Windows. */
  language: null as Language | null,
  mode: 'system' as Mode,
  /** Stronger text and edges. Auto follows Windows. */
  contrast: 'auto' as 'auto' | 'high' | 'normal',
  glass: 'clear' as Glass,
  /** Replaces the glass while the mode is Onyx. The glass is kept for when it isn't. */
  oled: null as Oled | null,
  /** null follows the theme. */
  pour: null as string | null,
  /** The app icon. 'theme' is the one in the theme's own colours. */
  icon: 'theme' as TileId,
  round: 10,
  spacing: 'cosy' as 'cosy' | 'compact',
  text: 14,
  motion: true,
  effects: true,
  /** Whether what's behind the page moves, in the styles that have something there. */
  scenery: true,
  /** Draws less. Auto is for PCs that need it: see slow_pc in the engine. */
  lite: 'auto' as 'auto' | 'on' | 'off',
  slim: false,
  /** The logo that fills as Decant opens. */
  splash: true,
  /** The first setup has been shown, or turned down. */
  met: false,
  /** What the app is made of: materials, icons, jars, sounds and movement. See src/look/looks.ts. */
  look: 'glass' as LookId,
  /** A style pack on top of it, by its id: see src/look/pack.ts. `look` is then the one it's based on, so an older Decant still has something to wear. */
  pack: null as string | null,
  sounds: false,
  /** With sound effects on, keys make a sound too. */
  typing: true,
  /** Plays when a clip is saved, whether or not the other sounds are on. */
  clipSound: true,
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
  /** Trims by copying the video, which takes a moment but can start a little early. */
  fastTrim: false,
  /** Exported videos are made small enough for Discord. */
  fitDiscord: false,
  /** Brings a video's sound to one loudness. */
  evenVideo: false,
  /** null is Decant in the Videos folder. */
  recordDir: null as string | null,
  /** null is the Windows Downloads folder. */
  downloadDir: null as string | null,
  /** Where add-ons are. null is Decant's own folder. The engine keeps this itself, so here it's only a copy: see addons.svelte.ts. */
  addonsDir: null as string | null,
  parallel: 2,
  imageQuality: 88,
  /** What a new photo takes over from the old one. */
  photoInfo: 'noPlace' as 'all' | 'noPlace' | 'none',
  /** New files get the dates of the original. */
  keepDates: false,
  targets: {} as Record<string, string>,
  download: { type: 'video' as 'video' | 'mp3' | 'm4a', height: 1080, subtitles: false },
  compress: { mode: 'size' as 'size' | 'quality', mb: 25, quality: 50, hevc: false, maxHeight: 0, gpu: true },
  presets: [
    preset('Discord clip', { mb: 20 }), preset('WhatsApp', { mb: 64 }), preset('Email', { mb: 18 }),
    preset('Website photo', { mode: 'quality', quality: 60, maxHeight: 1080 }),
  ],
  photo: { longest: 0, /** How many times larger than it was, instead of `longest`. */ larger: 0, how: 'ai' as How, marked: false, mark: { text: '', place: 'br', size: 5, strength: 70 }, back: 'keep' as 'keep' | 'clear' | 'colour' | 'blur', detail: 'standard' as Cut, colour: '#ffffff', target: 'same', /** How the eraser fills in what was there. */ eraser: 'ai' as How },
  sound: { fadeIn: 0, fadeOut: 0, even: false, target: 'mp3' },
  rename: { pattern: '{name}', find: '', replace: '', case: '', start: 1, digits: 0, lowerExt: false } as Rule,
  record: {
    source: { kind: 'screen', id: '' }, area: null, fps: 60, maxHeight: 0, quality: 1, hevc: false, cursor: true, sound: true, gameOnly: false,
    mic: false, micDevice: '', micVolume: 100, separate: true, app: '', autoMark: false,
  } as Capture,
  /** What's done with every recording, as in `clips.then`. */
  recordThen: '',
  /** Minimises Decant while it records. */
  recordHide: true,
  /** Counts to three before a recording starts. */
  countdown: false,
  /** Programs that count as games whatever they look like, and ones that never do, by file name without .exe. */
  gameAllow: [] as string[],
  gameIgnore: [] as string[],
  /** `then` is a preset's name, or "recipe:" and its id: a copy is made of every clip. `most` is how many GB they may take together, or 0. */
  clips: { on: false, screen: '', seconds: 30, onDisk: false, gamesOnly: false, gameSound: false, app: '', then: '', most: 0 },
  /** How the Clips page is sorted, and how loud it plays. */
  clipSort: 'new' as 'new' | 'old' | 'game' | 'big',
  clipVolume: 1,
  /** An empty one isn't set. */
  keys: { save: 'Ctrl+F10', record: 'Ctrl+F9', mark: '' },
  /** Keeps a list of what Decant has made, on this PC only. */
  remember: true,
  /** Edits save themselves until they're exported. */
  drafts: true,
  speech: 'fast' as 'fast' | 'accurate',
  /** The language that's spoken, as a short code. 'auto' finds out. */
  spoken: 'auto',
  /** How vocals are separated. Empty until somebody chooses. */
  vocals: '' as '' | 'ai' | 'basic',
  /** The same for cleaning voices, and how much. */
  cleaner: '' as '' | 'ai' | 'basic',
  cleanStrength: 80,
  /** How speech is told from quiet. The model is used whenever it's there, so this only says not to ask about it again. */
  speechFinder: '' as '' | 'basic',
  /** The language captions were translated into last. */
  translateTo: 'es',
  /** Who reads a voiceover, and how quickly. An AI voice, or the long name of one that Windows has. */
  voiceover: { voice: 'af_heart', speed: 1 },
  /** What reads text in pictures. Windows needs no download, and the other is an add-on. */
  reader: 'windows' as 'windows' | 'offline',
  /** Whoever sends something here has to type a PIN. Whether anybody can isn't kept: that's off each time Decant starts. */
  lanPin: true,
  /** A few steps with a name of their own. See steps.ts. */
  recipes: [] as Recipe[],
  /** Folders whose new files are seen to. See rules.ts. */
  watches: [] as WatchRule[],
  /** Projects opened or saved last, the newest first, for the list on the taskbar. */
  projects: [] as { path: string; at: number }[],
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
    // The first setup is for people who are new, not for everyone who updates.
    if (Object.keys(saved).length && !('met' in saved)) s.met = true
    s.hidden = s.hidden.filter((t) => TOOLS.includes(t))
    s.presets = s.presets.filter((p) => p && typeof p.name === 'string' && typeof p.mb === 'number')
    if (!TOOLS.includes(s.last)) s.last = 'convert'
    if (s.start !== 'last' && !TOOLS.includes(s.start)) s.start = 'last'
    if (!['system', 'light', 'slate', 'dark', 'oled'].includes(s.mode)) s.mode = 'system'
    if (!['auto', 'high', 'normal'].includes(s.contrast)) s.contrast = 'auto'
    if (!['new', 'old', 'game', 'big'].includes(s.clipSort)) s.clipSort = 'new'
    for (const k of ['gameAllow', 'gameIgnore'] as const) s[k] = s[k].filter((n) => typeof n === 'string' && n !== '')
    if (!(s.clips.most >= 0)) s.clips.most = 0
    if (!/^([a-z]{2,3}|auto)$/.test(s.spoken)) s.spoken = 'auto'
    if (!['', 'ai', 'basic'].includes(s.cleaner)) s.cleaner = ''
    if (!(s.cleanStrength >= 10 && s.cleanStrength <= 100)) s.cleanStrength = 80
    if (!['standard', 'high'].includes(s.photo.detail)) s.photo.detail = 'standard'
    if (![0, 2, 4].includes(s.photo.larger)) s.photo.larger = 0
    if (!['ai', 'basic'].includes(s.photo.how)) s.photo.how = 'ai'
    if (!['ai', 'basic'].includes(s.photo.eraser)) s.photo.eraser = 'ai'
    if (!/^[a-z]{2}$/.test(s.translateTo)) s.translateTo = 'es'
    if (!(s.voiceover.speed >= 0.5 && s.voiceover.speed <= 2)) s.voiceover.speed = 1
    if (!['windows', 'offline'].includes(s.reader)) s.reader = 'windows'
    s.clipVolume = Math.max(0, Math.min(1, s.clipVolume))
    if (typeof s.pour !== 'string' || !/^#[0-9a-f]{6}$/i.test(s.pour)) s.pour = null
    // A window from last time is long gone, and so is what an area was drawn on.
    if (s.record.source.kind === 'window') Object.assign(s.record, { source: fresh.record.source, area: null })
    // Tools added in a later version still have to show up for people with saved settings, and file tools got groups in rev 3.
    s.order = ordered(s.order, Number(saved.rev) || 0)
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
    }
    // Several folders can be watched since rev 4. What was saved about the one before stays in the file, for an older Decant.
    s.watches = Number(saved.rev) >= 4 ? rulesFrom(s.watches) : fromOne(saved.watch)
    s.recipes = recipesFrom(s.recipes)
    s.projects = s.projects.filter((p) => p && typeof p.path === 'string' && Number.isFinite(p.at))
    s.rev = Math.max(s.rev, 4)
    if (typeof s.pack !== 'string' || !/^[a-z0-9][a-z0-9-]{1,31}$/.test(s.pack)) s.pack = null
    // A world only comes with its pack.
    if (!Object.hasOwn(s.pack ? ALL : LOOKS, s.look)) s.look = 'glass'
    if (Object.hasOwn(RETIRED, s.glass)) { const gone = RETIRED[s.glass]; s.glass = gone.theme as Glass; s.pour ??= gone.accent ?? null }
    if (!GLASSES.includes(s.glass)) s.glass = 'clear'
    if (!TILE_IDS.includes(s.icon)) s.icon = 'theme'
    if (s.oled && !OLEDS.includes(s.oled)) s.oled = null
    return s
  } catch {
    return fresh
  }
}

export const settings = $state<Settings>(load())
export const save = () => localStorage.setItem(KEY, JSON.stringify(settings))

export function resetLook() {
  const { look, pack, mode, contrast, glass, oled, pour, icon, round, spacing, text, motion, effects, scenery, lite, slim, sounds, typing, clipSound, splash, volume, previews } = structuredClone(defaults)
  dressed.pack = null
  Object.assign(settings, { look, pack, mode, contrast, glass, oled, pour, icon, round, spacing, text, motion, effects, scenery, lite, slim, sounds, typing, clipSound, splash, volume, previews })
}

/** What "Fit for Discord" means: the person's own Discord preset, if they've kept one. */
export const discord = () => settings.presets.find((p) => /discord/i.test(p.name) && p.mode === 'size') ?? preset('Discord', { mb: 20 })
export const compressWith = (p: Omit<Preset, 'name'>, gpu: boolean) =>
  ({ targetMb: p.mode === 'size' ? p.mb : null, quality: p.quality, hevc: p.hevc, maxHeight: p.maxHeight || null, gpu })

const night = matchMedia('(prefers-color-scheme: dark)')
let dark = $state(night.matches)
night.onchange = () => (dark = night.matches)
// Windows has a setting for people who need stronger edges and text.
const stronger = matchMedia('(prefers-contrast: more)')
let asked = $state(stronger.matches)
stronger.onchange = () => (asked = stronger.matches)
const more = $derived(settings.contrast === 'high' || (settings.contrast === 'auto' && asked))
/** What Auto means at the moment. */
export const autoTone = (): Tone => (dark ? 'dark' : 'light')
/** Which set of colours is on screen now. */
export const tone = (): Tone => (settings.mode === 'system' ? (dark ? 'dark' : 'light') : settings.mode)
/** A theme as the sidebar's glass wants it: h is the glass, h2 the light coming through it, c how strong the colour is, pour the liquid. */
export function look(id: ThemeId) {
  const [h, h2, c] = THEMES[id].frame
  return { id, name: THEME_NAMES[id], h, h2, c: c / 0.066, pour: palette(THEMES[id], tone()).pour }
}
/** The style pack in use, if there is one and it could be read. */
export const pack = () => (dressed.pack && dressed.pack.id === settings.pack && dressed.pack.base === settings.look ? dressed.pack : null)
/** How the window is laid out. */
export const layout = () => ALL[settings.look].layout ?? 'side'
/** The colour somebody picked, or the one their style pack comes with. Otherwise it's the theme's. */
const accent = () => settings.pour ?? pack()?.pour ?? null
const worn = (): ThemeId => (settings.mode === 'oled' && settings.oled) || settings.glass
export const theme = () => { const t = look(worn()), own = pack()?.pour; return own ? { ...t, pour: palette(THEMES[worn()], tone(), { accent: own }).pour } : t }
/** Every colour in use. Text and edges in it can always be seen, whatever the theme or accent. */
const dyed = (t: Tone) => palette(THEMES[worn()], t, { frame: 'deep', accent: accent(), own: pack()?.colours[t], more })
const colours = $derived(dyed(tone()))
export const pourColour = () => colours.pour
/** The app icon in the theme's colours. It's drawn as for a dark room even in Light: the taskbar isn't the page. */
export function paint(): Paint {
  const t = THEMES[worn()], [h, h2, c] = t.frame, p = palette(t, 'dark', { accent: accent() })
  return { tile: hex(fit([0.27, c * 0.95, h])), tile2: hex(fit([0.43, c * 1.3, h2])), glass: hex(fit([0.94, Math.min(0.03, c * 0.3), h])), pale: p['pour-pale'], pour: p.pour, deep: p['pour-deep'], art: isWorld(settings.look) ? kit.logos[settings.look] : LOGOS[settings.look] }
}
/** What a mode looks like: its page, a card on it, and an edge. */
export const modeColours = (t: Tone) => { const p = palette(THEMES.clear, t); return [p.bg, p.surface, p.line] }

/** The colours of one tone, on the page. */
function wear(tone: Tone, p: Palette) {
  const root = document.documentElement
  const darkText = p['on-pour'] !== '#ffffff'
  // Ash and Onyx are both dark, with their own greys on top.
  root.dataset.mode = tone === 'light' ? 'light' : 'dark'
  root.dataset.tone = tone
  for (const k of WORN) root.style.setProperty(`--${k}`, p[k])
  // The sheen always moves away from the text colour, so it can only add contrast.
  root.style.setProperty('--gloss', darkText ? 'linear-gradient(oklch(1 0 0 / 0.3), transparent 60%)' : 'linear-gradient(transparent 40%, oklch(0 0 0 / 0.16))')
}
/** What `read` finds on the page in light if it's dark now, and the other way round. It's back as it was before anything is drawn. */
export function inOtherTone<T>(read: () => T): T {
  const other: Tone = tone() === 'light' ? 'dark' : 'light'
  wear(other, dyed(other))
  try { return read() } finally { wear(tone(), colours) }
}

export function applyLook(systemSolid: boolean, systemStill: boolean, slow: boolean) {
  const root = document.documentElement
  const glass = theme()
  wear(tone(), colours)
  root.dataset.look = settings.look
  void fonts(settings.look)
  // What a pack brings goes on the page itself, and comes off again with it. Every value here was put together by pack.ts.
  const p = pack(), own = p?.font ? `'Decant ${p.id}', ` : '', letters = p?.letters ?? (own ? 'sans' : null), world = isWorld(settings.look) ? WORLDS[settings.look] : null
  root.dataset.layout = layout()
  // Nothing in these is see-through, so nothing is worked out for what's behind them.
  root.toggleAttribute('data-opaque', isWorld(settings.look) || ['paper', 'deck', 'pixel'].includes(settings.look))
  if (letters === 'serif') void fonts('paper')
  const extras = {
    '--display': letters ? own + LETTERS[letters] : world?.display, '--ui': letters ? (p?.font === 'titles' ? (p.letters ? LETTERS[p.letters] : world?.ui) : own + LETTERS[letters]) : world?.ui,
    '--spring': p?.motion.spring, '--settle': p?.motion.settle,
    // Its bars and boxes are the colour of its panels, which its words were checked on.
    ...Object.fromEntries(['--lg', '--lg-thick'].map((k) => [k, p?.colours[tone()]?.surface && 'var(--surface)'])),
  }
  for (const [k, v] of Object.entries(extras)) if (v) root.style.setProperty(k, v); else root.style.removeProperty(k)
  if (p?.page) root.dataset.page = p.page; else delete root.dataset.page
  root.toggleAttribute('data-still', systemStill || !settings.motion)
  const lite = settings.lite === 'on' || (settings.lite === 'auto' && slow)
  root.toggleAttribute('data-lite', lite)
  root.toggleAttribute('data-solid', systemSolid || !settings.effects || lite || settings.contrast === 'high')
  const vars = {
    '--h': glass.h, '--h2': glass.h2, '--c': glass.c,
    '--round': `${settings.round}px`, '--gap': settings.spacing === 'compact' ? 0.65 : 1, '--text': `${settings.text}px`,
  }
  for (const [k, v] of Object.entries(vars)) root.style.setProperty(k, String(v))
}
