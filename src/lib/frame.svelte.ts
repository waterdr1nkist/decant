// The window itself: its state, its icon, and the questions asked before it closes. Where it opens is remembered in src-tauri/src/frame.rs.
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import type { Paint } from '../look/logo'
import { TILES, type TileId } from '../look/tiles'

const win = getCurrentWindow()
/** `film` is one thing on the page, such as a video, filling the whole display. */
export const frame = $state({ big: false, full: false, away: false, film: false })

/** Each is asked before the window closes, and can say no. */
const guards: (() => boolean | Promise<boolean>)[] = []
export const beforeClosing = (ask: () => boolean | Promise<boolean>) => { guards.push(ask) }
let asking = false
async function leave() {
  if (asking) return
  asking = true
  try {
    for (const ok of guards) if (!(await ok())) return
    win.destroy()
  } finally { asking = false }
}

export const minimise = () => win.minimize()
export const close = () => win.close()
export async function maximise() { if (frame.full) await fullscreen(); else await win.toggleMaximize() }
/** Shows one thing across the whole display, or puts it back. The window goes along by itself. */
export const fill = (el: HTMLElement): Promise<void> => (document.fullscreenElement ? document.exitFullscreen() : el.requestFullscreen())
export async function fullscreen() { if (frame.film) return document.exitFullscreen(); frame.full = !frame.full; await win.setFullscreen(frame.full) }

/** Follows what happens to the window. */
export function follow() {
  const look = async () => { frame.big = await win.isMaximized() }
  win.onResized(look)
  document.addEventListener('fullscreenchange', () => { frame.film = frame.full = !!document.fullscreenElement })
  win.onFocusChanged(({ payload }) => (frame.away = !payload))
  win.onCloseRequested((e) => { e.preventDefault(); leave() })
  look()
}

/** Every size Windows asks for. Same list as in src-tauri/src/icon.rs. */
const SIZES = [256, 64, 48, 40, 32, 24, 20, 16]
let wearing = ''
/** Puts the chosen icon on the window, the taskbar, the icon by the clock and Decant's own shortcuts. */
export async function dress(icon: TileId, paint: Paint) {
  const art = TILES[icon].draw('i', paint)
  if (art === wearing) return
  wearing = art
  const out = new Uint8Array(SIZES.reduce((n, s) => n + s * s * 4, 0))
  let at = 0
  for (const px of SIZES) {
    // Small ones lose a little of the tile's edge, so the mark itself is larger.
    const trim = px > 48 ? 0 : px > 24 ? 14 : 26
    const img = new Image(px, px)
    img.src = `data:image/svg+xml,${encodeURIComponent(art.replace('viewBox="0 0 512 512"', `width="${px}" height="${px}" viewBox="0 0 512 512"`))}`
    await img.decode()
    const g = new OffscreenCanvas(px, px).getContext('2d')!
    // A smaller mark on the same rounded tile: drawn slightly enlarged, then cut to the tile's own corners.
    g.beginPath(); g.roundRect(0, 0, px, px, px * 0.25); g.clip()
    const k = px / (512 - trim * 2)
    g.drawImage(img, -trim * k, -trim * k, 512 * k, 512 * k)
    out.set(g.getImageData(0, 0, px, px).data, at)
    at += px * px * 4
  }
  // The theme may have changed again while this was being drawn.
  if (art === wearing) await invoke('wear_icon', out)
}
