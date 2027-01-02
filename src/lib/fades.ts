/** Marks a list that scrolls with what's out of sight: `above`, `below`, and `long` if there's either. The styles fade those ends, so that nothing seems to be missing.
 *  A list that runs sideways works the same, and there the wheel moves it along. */
export function fades(el: HTMLElement) {
  const flat = getComputedStyle(el).flexDirection === 'row'
  const look = () => {
    const more = flat ? el.scrollWidth - el.clientWidth : el.scrollHeight - el.clientHeight, at = flat ? Math.abs(el.scrollLeft) : el.scrollTop
    el.classList.toggle('above', at > 1)
    el.classList.toggle('below', more - at > 1)
    el.classList.toggle('long', more > 1)
  }
  const wheel = (e: WheelEvent) => { if (!e.ctrlKey && Math.abs(e.deltaY) > Math.abs(e.deltaX) && el.scrollWidth > el.clientWidth) el.scrollBy({ left: e.deltaY * (getComputedStyle(el).direction === 'rtl' ? -1 : 1) }) }
  const watch = new ResizeObserver(look)
  watch.observe(el)
  el.addEventListener('scroll', look, { passive: true })
  if (flat) el.addEventListener('wheel', wheel, { passive: true })
  look()
  return () => { watch.disconnect(); el.removeEventListener('scroll', look); el.removeEventListener('wheel', wheel) }
}
