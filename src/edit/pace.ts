// Small sums for playing and drawing the timeline. Apart from the page so they can be tested.

/**
 * How fast a player should go to come back in step, `off` seconds ahead of the clock. Most of the time that's exactly as fast as it is:
 * changing speed is heard, so it only begins once it's worth it, and then goes on until it's right.
 */
export function nudge(off: number, was: number, heard: boolean): number {
  const far = Math.abs(off), [start, done, most] = heard ? [0.045, 0.012, 0.01] : [0.02, 0.006, 0.06]
  if (far < (was === 1 ? start : done)) return 1
  return 1 - Math.sign(off) * Math.min(most, Math.max(0.003, far / 4))
}
/** Too far off to catch up with. */
export const LOST = 0.22

/** What's drawn of something `width` pixels long, in whole tiles. Scrolling by a pixel then changes nothing until the next tile comes in sight. */
export function tiles([from, to]: [number, number], width: number, tile = 256): [number, number] {
  const near = (v: number) => Math.max(0, Math.min(width, v))
  const left = near(Math.floor(near(from - 60) / tile) * tile)
  return [left, Math.max(left, near(Math.ceil(near(to + 60) / tile) * tile))]
}

/** The nearest of some places if it's within `reach`, otherwise where it was. */
export function snapTo(t: number, spots: number[], reach: number): number {
  let near = t, by = reach
  for (const s of spots) if (Math.abs(s - t) < by) { by = Math.abs(s - t); near = s }
  return near
}
