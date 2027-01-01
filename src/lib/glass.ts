// Bends whatever is behind a floating bar around its edge, the way the rim of thick glass does.
// The bend comes from Snell's law on a rounded bevel, drawn into a displacement map the size of the bar.
// Only for the few bars that content scrolls under. See "Liquid Glass" in docs/DESIGN.md.

import { bevel } from './bevel'

const BLUR = 3.5

async function draw(filter: SVGFilterElement, w: number, h: number, radius: number) {
  const { map, most } = bevel(w, h, radius)
  const canvas = new OffscreenCanvas(w, h)
  canvas.getContext('2d')!.putImageData(new ImageData(map, w, h), 0, 0)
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
/** Styles with nothing see-through in them. */
const OPAQUE = ['paper', 'deck', 'pixel']
/** Whether there's anything to bend: not with solid glass, in performance mode or in a style without any. */
const bends = ({ dataset: d }: HTMLElement) => d.solid === undefined && d.lite === undefined && !OPAQUE.includes(d.look ?? '')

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
    // First, because reading sizes makes the browser lay the page out.
    const clear = bends(document.documentElement)
    if (!clear && size === 'solid') return
    const [w, h] = [el.offsetWidth, el.offsetHeight]
    const radius = Math.min(parseFloat(getComputedStyle(el).borderTopLeftRadius) || 0, h / 2)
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
  worn.observe(document.documentElement, { attributeFilter: ['style', 'data-look', 'data-solid', 'data-lite'] })
  return () => { watch.disconnect(); worn.disconnect(); clearTimeout(timer); svg.remove() }
}
