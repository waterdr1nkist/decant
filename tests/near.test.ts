import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { lacks } from '../src/lib/addon.ts'
import type { Device } from '../src/lib/api.ts'
import { among, digits, others, share, spaced, which } from '../src/lib/near.ts'

const device = (id: string, more: Partial<Device> = {}): Device => ({ id, name: id, kind: 'mobile', model: '', ip: `192.168.1.${id.length}`, port: 53317, ...more })

test('devices stay where they are as more are found', () => {
  let all: Device[] = []
  for (const d of [device('a'), device('bb'), device('a', { name: 'renamed' }), device('ccc')]) all = among(all, d)
  assert.deepEqual(all.map((d) => d.name), ['renamed', 'bb', 'ccc'])
  // LocalSend was opened again, so the same phone is somebody new.
  all = among(all, device('zz', { ip: '192.168.1.2' }))
  assert.deepEqual(all.map((d) => d.id), ['a', 'zz', 'ccc'])
  // Two programs on one PC are two devices.
  assert.equal(among(all, device('other', { ip: '192.168.1.1', port: 53318 })).length, 4)
})
test('a PIN reads the same however it was typed', () => {
  assert.equal(spaced('012345'), '012 345')
  assert.equal(digits(spaced('012345')), '012345')
  assert.equal(digits(' 12-34 ab 56\n'), '123456')
  assert.equal(spaced('1234'), '1234')
})
test('what’s on its way adds up', () => {
  assert.deepEqual([share(0, 10), share(5, 10), share(11, 10), share(0, 0)], [0, 0.5, 1, 1])
  assert.deepEqual([others({ names: ['a', 'b'], count: 2 }), others({ names: ['a', 'b'], count: 12 })], [0, 10])
  assert.deepEqual([which({ model: 'Pixel 9', ip: '10.0.0.2' }), which({ model: '', ip: '10.0.0.2' })], ['Pixel 9 · 10.0.0.2', '10.0.0.2'])
})
test('the offer to install offline OCR comes up for what the engine really says', () => {
  const said = /const MISSING: &str = "((?:[^"\\]|\\.)*)"/.exec(readFileSync('src-tauri/src/ocr.rs', 'utf8'))![1].replaceAll('\\"', '"')
  assert.ok(lacks(said) && said.includes('Offline OCR'))
  assert.ok(!lacks('No text was found in this picture.') && !lacks(''))
})
test('receiving is never remembered as on', () => {
  const code = readFileSync('src/lib/settings.svelte.ts', 'utf8')
  // Only whether a PIN is asked for is kept.
  assert.deepEqual(code.match(/^ {2}lan[A-Z]\w*:/gm), ['  lanPin:'])
  // And the engine is only told to start by the switch, or to start over while it's already on.
  const calls = ['src/App.svelte', 'src/pages/Settings.svelte', 'src/lib/near.svelte.ts'].flatMap((f) => readFileSync(f, 'utf8').match(/(?:near|this)\.receive\([^)]*\)/g) ?? [])
  assert.deepEqual(calls, ['near.receive(on)', 'this.receive(true)'])
  assert.match(readFileSync('src/lib/near.svelte.ts', 'utf8'), /if \(this\.on && [^\n]*this\.receive\(true\)/)
})
