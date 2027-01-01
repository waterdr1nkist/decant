import assert from 'node:assert/strict'
import { test } from 'node:test'
import { CAPTURE, grouped, ordered, PROFILES, TOOLS, type Tool } from '../src/lib/order.ts'

const OLD: Tool[] = ['convert', 'download', 'compress', 'video', 'sound', 'photo', 'pdf', 'record', 'clips', 'clean', 'rename', 'history']
const files = (order: Tool[]) => order.filter((t) => !CAPTURE.includes(t))

test('somebody who never moved a tool gets today’s order', () => {
  assert.deepEqual(ordered(OLD, 2), TOOLS)
  assert.deepEqual(ordered([...CAPTURE, ...files(OLD)], 2), TOOLS)
  // From before some of them existed.
  assert.deepEqual(ordered(['convert', 'download', 'compress', 'pdf'], 0), TOOLS)
  assert.deepEqual(ordered([], 2), TOOLS)
})
test('somebody who did keeps theirs, with new tools at the end', () => {
  const own: Tool[] = ['pdf', 'convert', 'download', 'compress', 'video', 'sound', 'photo', 'record', 'clips', 'clean', 'rename', 'history']
  assert.deepEqual(ordered(own, 2), own)
  assert.deepEqual(ordered(own.slice(0, 4), 2).slice(0, 4), own.slice(0, 4))
  assert.equal(ordered(own.slice(0, 4), 2).length, TOOLS.length)
})
test('the old order chosen on purpose, after the change, stays', () => assert.deepEqual(files(ordered(OLD, 3)), files(OLD)))
test('rubbish in saved settings costs nothing', () => assert.deepEqual([...ordered(['pdf', 'pdf', 'nope', 7, null, 'convert'], 2)].sort(), [...TOOLS].sort()))

test('tools are under headings until their groups are split up', () => {
  assert.deepEqual(grouped(files(TOOLS)).map((g) => [g.name, g.tools.length]), [['Process', 4], ['Edit', 4], ['Organise', 2]])
  // Whole groups can trade places, and a hidden tool doesn't matter.
  assert.deepEqual(grouped(['pdf', 'video', 'convert', 'history']).map((g) => g.name), ['Edit', 'Process', 'Organise'])
  assert.deepEqual(grouped(['convert', 'pdf', 'compress']), [{ name: '', tools: ['convert', 'pdf', 'compress'] }])
  assert.deepEqual(grouped(['convert', 'compress']), [{ name: '', tools: ['convert', 'compress'] }])
  assert.deepEqual(grouped([]), [{ name: '', tools: [] }])
})
test('each place to start from shows real tools, once', () => {
  for (const [name, shows] of PROFILES) {
    assert.equal(new Set(shows).size, shows.length, name)
    assert.ok(shows.every((t) => TOOLS.includes(t)), name)
  }
  assert.equal(PROFILES.at(-1)![1].length, TOOLS.length)
})
