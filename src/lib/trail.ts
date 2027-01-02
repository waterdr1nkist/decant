// Where somebody has been, for the mouse's side buttons. A place is a page, or the Clips page with one clip open.
export type Place<View extends string = string> = { view: View; clip: string | null }
const MOST = 50
const same = (a: Place, b: Place) => a.view === b.view && a.clip === b.clip

export class Trail<View extends string> {
  #been: Place<View>[] = []
  #next: Place<View>[] = []
  #at: Place<View> | null = null

  /** Say where they are now, however they got there. Saying it twice does nothing. */
  visit(to: Place<View>) {
    const at = this.#at
    if (at && same(at, to)) return
    this.#at = to
    const here = at?.view === to.view
    // The next clip, or the same one with a new name. Back is still all clips.
    if (here && at.clip && to.clip) return
    // Closing a clip is going back, whichever way it's done.
    if (here && at.clip) { if (this.#been.at(-1)?.view === to.view) this.#been.pop(); this.#next.push(at); return }
    if (at) this.#been.push(at)
    // A clip can be opened from anywhere, such as the message that says it's saved. All clips still come before it.
    if (to.clip && !here) this.#been.push({ view: to.view, clip: null })
    this.#been.splice(0, this.#been.length - MOST)
    this.#next = []
  }
  /** Where to go, or null if there's nowhere. Places that are gone, such as a deleted clip, are passed over. */
  back(there: (p: Place<View>) => boolean) { return this.#go(this.#been, this.#next, there) }
  forward(there: (p: Place<View>) => boolean) { return this.#go(this.#next, this.#been, there) }
  #go(from: Place<View>[], to: Place<View>[], there: (p: Place<View>) => boolean) {
    for (let p = from.pop(); p; p = from.pop()) {
      if (!there(p) || (this.#at && same(p, this.#at))) continue
      if (this.#at) to.push(this.#at)
      return (this.#at = p)
    }
    return null
  }
}
