/** A few things being edited, one of them on the bench. */
export class Reel<T extends { id: number }> {
  all = $state<T[]>([])
  at = $state(0)
  get now() { return this.all[Math.min(this.at, this.all.length - 1)] as T | undefined }
  remove(c: T) {
    this.all = this.all.filter((x) => x !== c)
    this.at = Math.max(0, Math.min(this.at, this.all.length - 1))
  }
  move(i: number, by: number) {
    const c = [...this.all]
    ;[c[i], c[i + by]] = [c[i + by], c[i]]
    this.all = c
    if (this.at === i) this.at = i + by
    else if (this.at === i + by) this.at = i
  }
}
