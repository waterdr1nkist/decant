import assert from 'node:assert/strict'
import { test } from 'node:test'
import { fromOne, into, reads, rulesFrom } from '../src/lib/rules.ts'

test('the one watched folder there used to be becomes the first rule', () => {
  assert.deepEqual(fromOne({ on: true, dir: 'D:\\Shots', then: 'webp' }), [{ id: '1', on: true, dir: 'D:\\Shots', then: 'webp' }])
  assert.deepEqual(fromOne({ on: true, dir: 'D:\\Shots', then: 'preset:For email' }), [{ id: '1', on: true, dir: 'D:\\Shots', then: 'preset:For email' }])
})
test('one that was off stays off', () => assert.deepEqual(fromOne({ on: false, dir: 'C:\\In', then: 'jpg' }), [{ id: '1', on: false, dir: 'C:\\In', then: 'jpg' }]))
test('without a folder there is nothing to keep', () => { for (const w of [undefined, null, {}, { on: false, dir: null, then: 'jpg' }, { on: true, dir: '', then: 'jpg' }]) assert.deepEqual(fromOne(w), []) })
test('rules that cannot be read are left out, and the others stay', () => {
  const rule = { id: '2', on: true, dir: 'C:\\In', then: 'clean' }
  assert.deepEqual(rulesFrom([null, 'x', { ...rule, dir: '' }, { ...rule, on: 1 }, { ...rule, then: undefined }, rule, { ...rule, dir: 'C:\\Same id' }]), [rule])
  assert.deepEqual(rulesFrom(undefined), [])
  assert.deepEqual(rulesFrom([{ ...rule, more: 1 }]), [rule])
})
test('what a rule does is read from its one word', () => {
  assert.deepEqual(reads('mp3'), { do: 'convert', target: 'mp3' })
  assert.deepEqual(reads('clean'), { do: 'clean' })
  assert.deepEqual(reads('preset:Small: really'), { do: 'compress', preset: 'Small: really' })
  assert.deepEqual(reads('recipe:12'), { do: 'recipe', id: '12' })
})
test('results go inside the folder', () => {
  assert.equal(into({ dir: 'C:\\In' }), 'C:\\In\\Decant')
  assert.equal(into({ dir: 'D:\\' }), 'D:\\Decant')
})
