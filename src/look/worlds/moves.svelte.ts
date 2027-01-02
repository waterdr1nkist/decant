// The moments a world can answer with a movement of its own. Call these from its components. None of them fires when nothing should move.
import { tick, untrack } from 'svelte'
import { app } from '../../lib/app.svelte'
import { lite, still } from '../../lib/feel'
import { kit } from './kit.svelte'

const calm = () => still() || lite() || document.hidden
/** Another page has just been put in place. `back` is whether its tool comes before the last one's. */
export function onpage(move: (back: boolean) => void) {
  let first = true
  $effect(() => {
    void app.view
    let live = true
    untrack(() => { if (first) first = false; else if (!calm()) void tick().then(() => { if (live) move(document.querySelector('.frame')?.classList.contains('up') ?? false) }) })
    return () => { live = false }
  })
}
/** A file is ready. Several at once come as one. */
export function ondone(move: () => void) {
  let first = true, wait: ReturnType<typeof setTimeout>
  $effect(() => {
    void kit.done
    untrack(() => { if (first) first = false; else if (!calm()) { clearTimeout(wait); wait = setTimeout(move, 120) } })
    return () => clearTimeout(wait)
  })
}
