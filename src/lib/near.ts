// What the windows for sending and receiving work out. Kept apart from them, so it can be tested.
import type { Ask, Device } from './api'

/** The list with one more in it. One that's already there stays in its place, since somebody may be about to click. */
export function among(all: Device[], d: Device): Device[] {
  const at = all.findIndex((x) => x.id === d.id || (x.ip === d.ip && x.port === d.port))
  return at < 0 ? [...all, d] : all.with(at, d)
}
/** What tells two devices with the same name apart. */
export const which = (d: Pick<Device, 'model' | 'ip'>) => [d.model, d.ip].filter(Boolean).join(' · ')
export const handheld = (kind: string) => kind === 'mobile'
/** How many files there are besides the ones that are listed. */
export const others = (a: Pick<Ask, 'names' | 'count'>) => Math.max(0, a.count - a.names.length)
/** A PIN the way it's read out: 123 456. */
export const spaced = (pin: string) => pin.replace(/^(\d{3})(\d{3})$/, '$1 $2')
/** What was typed or pasted for one, without the space. */
export const digits = (typed: string) => typed.replace(/\D/g, '').slice(0, 10)
/** How far along it is, from 0 to 1. Nothing but empty files is done at once. */
export const share = (done: number, of: number) => (of > 0 ? Math.min(1, done / of) : 1)
