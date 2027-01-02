// Frames drawn by hand. Each is an SVG cut in nine, with {names} where its colours go. CSS can't reach into a picture, so they're filled in here,
// from whatever colours are worn, and handed back as --f-name for `border-image` and --i-name for a background. They're drawn again when the colours change.
export type Art = Record<string, { w: number; h: number; slice: number[] | null; body: string }>

/** `colours` says which custom property each name is, and `reach` how far a frame stands out past its box: top, right, bottom, left. */
export function ink(art: Art, colours: Record<string, string>, reach: (name: string) => string): () => void {
  const root = document.documentElement, sheet = new CSSStyleSheet()
  let last = ''
  function draw() {
    const now = getComputedStyle(root), is = Object.fromEntries(Object.entries(colours).map(([k, v]) => [k, now.getPropertyValue(v).trim() || '#0000']))
    const key = Object.values(is).join()
    if (key === last) return
    last = key
    sheet.replaceSync(`:root{${Object.entries(art).map(([name, a]) => {
      const url = `url("data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="${a.w}" height="${a.h}" viewBox="0 0 ${a.w} ${a.h}">${a.body.replace(/\{(\w+)\}/g, (_, c) => is[c] ?? c)}</svg>`)}")`
      return a.slice ? `--f-${name}:${url} ${a.slice.join(' ')} fill/${a.slice.map((v) => `${v}px`).join(' ')}/${reach(name)} round;` : `--i-${name}:${url};`
    }).join('')}}`)
  }
  draw()
  document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet]
  // This is told before the next frame is painted, so a box is never seen in the last theme's ink.
  const watch = new MutationObserver(draw)
  watch.observe(root, { attributes: true, attributeFilter: ['style', 'data-tone', 'data-mode', 'data-look', 'data-more'] })
  return () => { watch.disconnect(); document.adoptedStyleSheets = document.adoptedStyleSheets.filter((s) => s !== sheet) }
}
