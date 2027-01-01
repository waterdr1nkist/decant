// Bends whatever is behind a floating bar around its edge, the way the rim of thick glass does.
// The bend comes from Snell's law on a rounded bevel, drawn into a displacement map the size of the bar.
// Only for the few bars that content scrolls under. See "Liquid Glass" in docs/DESIGN.md.

const BEVEL = 16 // how far in from the edge the glass curves, in px
const DEPTH = 20 // how thick it is, in px
const BLUR = 3.5
const INDEX = 1.5 // glass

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

async function draw(filter: SVGFilterElement, w: number, h: number, radius: number) {
  const bevel = Math.min(BEVEL, h / 2)
  const { steps, most } = bend(bevel)
  const canvas = new OffscreenCanvas(w, h)
  const g = canvas.getContext('2d')!
  const map = g.createImageData(w, h)
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const px = x + 0.5 - w / 2
      const py = y + 0.5 - h / 2
      // Distance in from the edge of a rounded rectangle, and which way that edge faces.
      const qx = Math.abs(px) - w / 2 + radius
      const qy = Math.abs(py) - h / 2 + radius
      const corner = Math.hypot(Math.max(qx, 0), Math.max(qy, 0))
      const inside = radius - corner - Math.min(Math.max(qx, qy), 0)
      const push = inside >= 0 && inside < bevel ? steps[Math.floor((inside / bevel) * 64)] : 0
      const nx = corner ? Math.max(qx, 0) / corner : Number(qx > qy)
      const ny = corner ? Math.max(qy, 0) / corner : Number(qx <= qy)
      // Red moves sideways and green moves up and down. The middle value means no move.
      const i = (y * w + x) * 4
      map.data[i] = 127.5 - nx * Math.sign(px) * push * 127
      map.data[i + 1] = 127.5 - ny * Math.sign(py) * push * 127
      map.data[i + 2] = 128
      map.data[i + 3] = 255
    }
  }
  g.putImageData(map, 0, 0)
  const file = new FileReader()
  const read = new Promise((r) => (file.onload = r))
  file.readAsDataURL(await canvas.convertToBlob())
  await read
  for (const [k, v] of Object.entries({ x: 0, y: 0, width: w, height: h })) filter.setAttribute(k, String(v))
  filter.innerHTML = `<feGaussianBlur in="SourceGraphic" stdDeviation="${BLUR}" result="soft"/>
    <feImage href="${file.result}" x="0" y="0" width="${w}" height="${h}" preserveAspectRatio="none" result="map"/>
    <feDisplacementMap in="soft" in2="map" scale="${2 * most}" xChannelSelector="R" yChannelSelector="G"/>`
}

let count = 0

/** Attach to an element with the `lg` class. Until the bend is drawn, and while its size is changing, it's plain blurred glass. */
export function lens(el: HTMLElement) {
  const SVG = 'http://www.w3.org/2000/svg'
  const svg = document.createElementNS(SVG, 'svg')
  svg.style.cssText = 'position:absolute;width:0;height:0'
  svg.ariaHidden = 'true'
  const filter = svg.appendChild(document.createElementNS(SVG, 'filter'))
  filter.id = `lens-${++count}`
  filter.setAttribute('filterUnits', 'userSpaceOnUse')
  filter.setAttribute('color-interpolation-filters', 'sRGB')
  document.body.append(svg)

  let size = ''
  let timer: ReturnType<typeof setTimeout>
  const look = () => {
    const [w, h] = [el.offsetWidth, el.offsetHeight]
    const radius = Math.min(parseFloat(getComputedStyle(el).borderTopLeftRadius) || 0, h / 2)
    // Solid glass bends nothing, and neither do the styles without any.
    const clear = !document.documentElement.hasAttribute('data-solid') && getComputedStyle(el).backdropFilter !== 'none'
    const now = clear ? `${w} ${h} ${radius}` : 'solid'
    if (!w || !h || now === size) return
    clearTimeout(timer)
    el.style.removeProperty('--lens')
    if (!clear) { size = now; return }
    timer = setTimeout(async () => {
      size = now
      await draw(filter, w, h, radius)
      if (size === now) el.style.setProperty('--lens', `url(#${filter.id})`)
    }, size ? 90 : 0)
    size = ' '
  }
  const watch = new ResizeObserver(look)
  watch.observe(el, { box: 'border-box' })
  // The Corners slider and the styles change how round it is without changing its size.
  const worn = new MutationObserver(look)
  worn.observe(document.documentElement, { attributeFilter: ['style', 'data-look', 'data-solid'] })
  return () => { watch.disconnect(); worn.disconnect(); clearTimeout(timer); svg.remove() }
}
