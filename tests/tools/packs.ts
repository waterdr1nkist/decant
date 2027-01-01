// The style packs that come with Decant, read the way the app reads them.
import { readdirSync, readFileSync } from 'node:fs'
import { readPack, type Raw } from '../../src/look/pack.ts'

const home = new URL('../../src-tauri/looks/', import.meta.url)
export const raw = (id: string): Raw => ({ id, own: true, installed: false, bytes: 0, font: false, text: Object.fromEntries(readdirSync(new URL(`${id}/`, home)).map((f) => [f, readFileSync(new URL(`${id}/${f}`, home), 'utf8')])) })
export const IDS = readdirSync(home)
export const CURATED = IDS.map((id) => { const p = readPack(raw(id)); if ('trouble' in p) throw new Error(`${id}: ${p.trouble}`); return p })
