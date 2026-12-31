// The window itself: its state, its icon, and the questions asked before it closes. Where it opens is remembered in src-tauri/src/frame.rs.
import { Image as Icon } from '@tauri-apps/api/image'
import { getCurrentWindow } from '@tauri-apps/api/window'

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

/** Follows what happens to the window. */
export function follow() {
  const look = async () => { frame.big = await win.isMaximized() }
  win.onResized(look)
  win.onFocusChanged(({ payload }) => (frame.away = !payload))
  win.onCloseRequested((e) => { e.preventDefault(); leave() })
  look()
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
