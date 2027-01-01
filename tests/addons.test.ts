import assert from 'node:assert/strict'
import { test } from 'node:test'
import { among, mb, toGet, total } from '../src/lib/addon.ts'
import { ADDON, SETTINGS } from '../src/lib/also.ts'
import type { Addon } from '../src/lib/api.ts'
import { score } from '../src/lib/match.ts'

const addon = (id: string, more: Partial<Addon> = {}): Addon => ({ id, name: id, summary: '', category: 'audio', installed: false, damaged: false, bytes: 0, size: 1e6, partial: 0, version: 1, deps: [], dependents: [], used_by: [], license: 'MIT', license_url: '', prefers_gpu: false, shared: false, legacy_path: null, ...more })

test('only what’s installed takes up room', () => {
  const all = [addon('a', { installed: true, bytes: 574_041_195 }), addon('b', { installed: true, bytes: 59_074_650 }), addon('c', { installed: true, bytes: 44_173_029 }), addon('d', { size: 59_707_625 })]
  const { count, bytes } = total(all)
  assert.equal(`${mb(bytes)} ${count}`, '677 MB 3')
  assert.deepEqual([0, 20_000, 59_707_625, 1_250_000_000].map(mb), ['0 MB', '1 MB', '60 MB', '1.3 GB'])
})
test('each tab has its own, and looks share one with workflow', () => {
  const all = [addon('a'), addon('b', { category: 'photo', installed: true }), addon('c', { category: 'looks' }), addon('d', { category: 'workflow' })]
  const ids = (f: Parameters<typeof among>[1]) => among(all, f).map((a) => a.id).join('')
  assert.deepEqual([ids('all'), ids('installed'), ids('audio'), ids('photo'), ids('workflow'), ids('pdf')], ['abcd', 'b', 'a', 'b', 'cd', ''])
})
test('what it needs is counted once, and only if it isn’t here', () => {
  const all = [addon('one', { deps: ['two', 'engine'] }), addon('two', { deps: ['engine'], size: 2e6 }), addon('engine', { size: 4e6 })]
  const got = toGet(all[0], all)
  assert.deepEqual([got.size, got.also.map((a) => a.id)], [7e6, ['two', 'engine']])
  assert.equal(toGet(all[0], [all[0], all[1], addon('engine', { installed: true })]).size, 3e6)
  // A list that goes round in circles still ends.
  assert.equal(toGet(addon('x', { deps: ['y'] }), [addon('x', { deps: ['y'] }), addon('y', { deps: ['x'] })]).size, 2e6)
})
test('the words people type find the right one', () => {
  const names: Record<string, string> = { 'whisper-fast': 'Speech model (fast)', 'whisper-accurate': 'Speech model (accurate)', 'vocals-ai': 'AI vocal remover', 'bg-remover': 'Background remover', 'bg-remover-hd': 'Background remover (high detail)', 'ocr-offline': 'Offline OCR', 'onnx-directml': 'Modern AI Runtime',
    'whisper-vulkan': 'Faster captions (graphics card)', 'privacy-blur': 'Face finder', 'silero-vad': 'Speech finder', 'voice-denoise': 'AI voice cleaner', 'upscaler': 'AI upscaler', 'slowmo-ai': 'Smooth slow motion',
    'magic-eraser': 'Magic eraser', 'translate-en-es': 'English to Spanish', 'translate-en-fr': 'English to French', 'translate-en-de': 'English to German', 'voiceover': 'AI narrator' }
  // With the head start each kind gets in Find.svelte.
  const all = [...Object.entries(names).map(([id, n]) => [id, n, ADDON[id], 10] as const), ...SETTINGS.map(([n, , also]) => [n, n, also, 4] as const)]
  const best = (typed: string) => all.map(([id, n, also, lead]) => ({ id, s: score(typed, n, also), lead })).filter((x) => x.s !== null).sort((a, b) => b.s! + b.lead - a.s! - a.lead)[0]?.id
  assert.match(best('whisper')!, /^whisper-/)
  assert.deepEqual([best('background'), best('vocals'), best('add-ons'), best('addons')], ['bg-remover', 'vocals-ai', 'Add-ons', 'Add-ons'])
  assert.deepEqual(['blur faces', 'noise', 'dead air', 'vulkan', 'ocr', 'hair', 'upscale', 'slow motion', 'rife'].map(best), ['privacy-blur', 'voice-denoise', 'silero-vad', 'whisper-vulkan', 'ocr-offline', 'bg-remover-hd', 'upscaler', 'slowmo-ai', 'slowmo-ai'])
  assert.deepEqual(['erase', 'lama', 'spanish', 'french', 'deutsch', 'read aloud', 'kokoro'].map(best), ['magic-eraser', 'magic-eraser', 'translate-en-es', 'translate-en-fr', 'translate-en-de', 'voiceover', 'voiceover'])
  assert.deepEqual(['localsend', 'airdrop', 'ask for a pin', 'text recognition'].map(best), ['Receive from phone', 'Receive from phone', 'Ask for a PIN', 'Text recognition'])
  assert.deepEqual(Object.keys(ADDON).sort(), Object.keys(names).sort())
})
