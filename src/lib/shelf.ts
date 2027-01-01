type Kept<T> = { made: Promise<T>; users: number; gone: boolean }

/** Pictures the page holds on to. One that's in use is never thrown away; of the rest, those used longest ago go first. */
export class Shelf<T> {
  #have = new Map<string, Kept<T>>()
  #most: number
  #free: (thing: T) => void
  constructor(most: number, free: (thing: T) => void) { this.#most = most; this.#free = free }
  get size() { return this.#have.size }
  /** Hands out what's kept under `key`, making it first if it has to. Say `done` once it's off the screen. One that fails is forgotten, so it's tried again next time. */
  take(key: string, make: () => Promise<T>) {
    const old = this.#have.get(key)
    const k: Kept<T> = old ?? { made: make(), users: 0, gone: false }
    if (old) this.#have.delete(key) // put back at the end, as the last one used
    else k.made.catch(() => { if (this.#have.get(key) === k) this.#have.delete(key) })
    k.users++
    this.#have.set(key, k)
    this.#trim()
    let held = true
    return { made: k.made, done: () => {
      if (!held) return
      held = false
      k.users--
      if (k.gone) this.#drop(k)
      else this.#trim()
    } }
  }
  /** What's kept under these keys is out of date. Anything still showing one keeps it until it's done. */
  forget(which: (key: string) => boolean = () => true) {
    for (const [key, k] of this.#have) if (which(key)) { this.#have.delete(key); k.gone = true; this.#drop(k) }
  }
  #trim() {
    for (const [key, k] of this.#have) {
      if (this.#have.size <= this.#most) return
      if (!k.users) { this.#have.delete(key); this.#drop(k) }
    }
  }
  #drop(k: Kept<T>) { if (!k.users) k.made.then(this.#free, () => {}) }
}

/** Does things a few at a time, the newest first: that's what's on screen. */
export function turns(most: number) {
  const line: (() => Promise<unknown>)[] = []
  let busy = 0
  const pump = () => { while (busy < most && line.length) { busy++; line.pop()!().finally(() => { busy--; pump() }) } }
  return <T>(go: () => Promise<T>) => new Promise<T>((ok, no) => { line.push(() => go().then(ok, no)); pump() })
}
