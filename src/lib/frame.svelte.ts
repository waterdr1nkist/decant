// The window itself: its size, its icon, and the questions asked before it closes.
import { Image as Icon } from '@tauri-apps/api/image'
import { availableMonitors, getCurrentWindow, PhysicalPosition, PhysicalSize } from '@tauri-apps/api/window'

const win = getCurrentWindow()
export const frame = $state({ big: false, full: false, away: false })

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
export async function fullscreen() { frame.full = !frame.full; await win.setFullscreen(frame.full) }

const KEY = 'decant.window'
type Spot = { x: number; y: number; w: number; h: number; big: boolean }

/** Puts the window back where it was, unless that screen is no longer there. Then keeps note of where it goes. */
export async function settle() {
  try {
    const s: Spot | null = JSON.parse(localStorage.getItem(KEY) ?? 'null')
    if (s) {
      const seen = (await availableMonitors()).some(({ position: p, size: m }) => s.x + s.w / 2 > p.x && s.x + s.w / 2 < p.x + m.width && s.y > p.y - 20 && s.y < p.y + m.height - 80)
      if (seen) { await win.setPosition(new PhysicalPosition(s.x, s.y)); await win.setSize(new PhysicalSize(s.w, s.h)) }
      if (s.big) await win.toggleMaximize()
    }
  } catch { /* it opens where Windows puts it */ }
  await win.show()
  let timer: ReturnType<typeof setTimeout>
  const note = () => { clearTimeout(timer); timer = setTimeout(remember, 250) }
  async function remember() {
    frame.big = await win.isMaximized()
    if (frame.full || (await win.isMinimized())) return
    const old: Spot | null = JSON.parse(localStorage.getItem(KEY) ?? 'null')
    const [p, s] = await Promise.all([win.outerPosition(), win.innerSize()])
    // While it's maximised, keep the size it goes back to.
    const spot = frame.big ? { ...(old ?? { x: p.x + 60, y: p.y + 60, w: 1180, h: 780 }), big: true } : { x: p.x, y: p.y, w: s.width, h: s.height, big: false }
    localStorage.setItem(KEY, JSON.stringify(spot))
  }
  win.onResized(async () => { frame.big = await win.isMaximized(); note() })
  win.onMoved(note)
  win.onFocusChanged(({ payload }) => (frame.away = !payload))
  win.onCloseRequested((e) => { e.preventDefault(); leave() })
  frame.big = await win.isMaximized()
}

/** The taskbar button wears the theme too. */
export async function dress(back: string, glass: string, pour: string) {
  const { flask } = await import('./flask')
  const px = 64
  const canvas = new OffscreenCanvas(px, px)
  const g = canvas.getContext('2d')!
  const k = px / 512
  g.scale(k, k)
  g.fillStyle = back
  g.beginPath(); g.roundRect(0, 0, 512, 512, 112); g.fill()
  const shape = new Path2D()
  shape.addPath(new Path2D(flask), new DOMMatrix().translate(256, 256).rotate(38).translate(-256, -256))
  g.clip(shape)
  g.fillStyle = glass; g.fillRect(0, 0, 512, 512)
  g.fillStyle = pour; g.fillRect(0, 262, 512, 250)
  await win.setIcon(await Icon.new(new Uint8Array(g.getImageData(0, 0, px, px).data.buffer), px, px))
}
