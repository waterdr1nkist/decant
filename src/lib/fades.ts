/** Marks a list that scrolls with what's out of sight: `above`, `below`, and `long` if there's either. The styles fade those ends, so that nothing seems to be missing. */
export function fades(el: HTMLElement) {
  const look = () => {
    const more = el.scrollHeight - el.clientHeight, above = el.scrollTop > 1, below = more - el.scrollTop > 1
    el.classList.toggle('above', above)
    el.classList.toggle('below', below)
    el.classList.toggle('long', more > 1)
  }
  const watch = new ResizeObserver(look)
  watch.observe(el)
  el.addEventListener('scroll', look, { passive: true })
  look()
  return () => { watch.disconnect(); el.removeEventListener('scroll', look) }
}
