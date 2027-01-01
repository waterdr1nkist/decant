// The picture that tells the browser how far to bend light at each point of a glass bar. Red moves it sideways, green up and down.
// Nothing here draws, so tests/bevel.test.ts can try it.

const BEVEL = 16 // how far in from the edge the glass curves, in px
const DEPTH = 20 // how thick it is, in px
const INDEX = 1.5 // glass
/** No move at all: the middle value of every colour, and solid. The bytes are the same either way round, apart from that. */
const FLAT = 0xff808080

/** Height of the glass from its edge (0) to where it turns flat (1). A squircle, so there's no hard inner line. */
const height = (x: number) => (1 - (1 - x) ** 4) ** 0.25

/** How far light is pushed at each step across the bevel, from 0 to 1, and what 1 is in px. */
function bend(bevel: number) {
  const steps = Array.from({ length: 64 }, (_, i) => {
    const x = Math.max(0.004, i / 64)
    const slope = ((height(Math.min(1, x + 0.002)) - height(x - 0.002)) / 0.004) * (DEPTH / bevel)
    const angle = Math.atan(slope)
    return Math.tan(angle - Math.asin(Math.sin(angle) / INDEX)) * DEPTH * (1 + height(x))
  })
  const most = Math.max(...steps)
  return { steps: steps.map((s) => s / most), most }
}

/** The map for a bar of this size, and how many px its strongest colour stands for. Most of a bar is flat, so only its rim is worked out. */
export function bevel(w: number, h: number, radius: number): { map: Uint8ClampedArray<ArrayBuffer>; most: number } {
  const deep = Math.min(BEVEL, h / 2)
  const { steps, most } = bend(deep)
  const map = new Uint8ClampedArray(w * h * 4)
  new Uint32Array(map.buffer).fill(FLAT)
  // Along the top and bottom the rim is as deep as the bevel. At the sides it also has to take in the rounded corners.
  const side = Math.ceil(Math.max(deep, radius))
  for (let y = 0; y < h; y++) {
    const across = y < deep || y >= h - deep
    for (let x = 0; x < w; x++) {
      if (!across && x === side && w - side > x) x = w - side
      const px = x + 0.5 - w / 2
      const py = y + 0.5 - h / 2
      // Distance in from the edge of a rounded rectangle, and which way that edge faces.
      const qx = Math.abs(px) - w / 2 + radius
      const qy = Math.abs(py) - h / 2 + radius
      const corner = Math.hypot(Math.max(qx, 0), Math.max(qy, 0))
      const inside = radius - corner - Math.min(Math.max(qx, qy), 0)
      if (inside < 0 || inside >= deep) continue
      const push = steps[Math.floor((inside / deep) * 64)]
      const i = (y * w + x) * 4
      map[i] = 127.5 - (corner ? Math.max(qx, 0) / corner : Number(qx > qy)) * Math.sign(px) * push * 127
      map[i + 1] = 127.5 - (corner ? Math.max(qy, 0) / corner : Number(qx <= qy)) * Math.sign(py) * push * 127
    }
  }
  return { map, most }
}
