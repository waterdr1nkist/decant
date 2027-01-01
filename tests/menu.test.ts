import assert from 'node:assert/strict'
import { test } from 'node:test'
import { asks, move, within } from '../src/lib/menu.ts'

test('the arrows go round, and Home and End go to the ends', () => {
  assert.equal(move('ArrowDown', -1, 4), 0)
  assert.equal(move('ArrowUp', -1, 4), 3)
  assert.equal(move('ArrowDown', 3, 4), 0)
  assert.equal(move('ArrowUp', 0, 4), 3)
  assert.equal(move('ArrowUp', 2, 4), 1)
  assert.equal(move('Home', 2, 4), 0)
  assert.equal(move('End', 1, 4), 3)
})
test('other keys, and an empty menu, move nothing', () => {
  for (const key of ['ArrowLeft', 'ArrowRight', 'Enter', 'Escape', 'Tab', 'a']) assert.equal(move(key, 1, 4), undefined, key)
  assert.equal(move('ArrowDown', -1, 0), undefined)
})
test('the menu key and Shift+F10 ask for it', () => {
  const key = (key: string, more = {}) => asks({ key, shiftKey: false, ctrlKey: false, altKey: false, ...more })
  assert.ok(key('ContextMenu'))
  assert.ok(key('F10', { shiftKey: true }))
  assert.ok(!key('F10'))
  assert.ok(!key('F10', { shiftKey: true, ctrlKey: true }))
  assert.ok(!key('Enter'))
})

const menu = { w: 200, h: 300 }, room = { w: 1000, h: 700 }
test('it opens at the pointer where there is room', () => assert.deepEqual(within({ x: 100, y: 80 }, menu, room), { x: 100, y: 80 }))
test('it opens on the other side of the pointer where there is not', () => {
  assert.deepEqual(within({ x: 950, y: 80 }, menu, room), { x: 750, y: 80 })
  assert.deepEqual(within({ x: 100, y: 650 }, menu, room), { x: 100, y: 350 })
})
test('it opens to the left where people read that way', () => {
  assert.deepEqual(within({ x: 500, y: 80 }, menu, room, true), { x: 300, y: 80 })
  assert.deepEqual(within({ x: 90, y: 80 }, menu, room, true), { x: 90, y: 80 })
})
test('all of it is in the window wherever it is asked for', () => {
  for (const left of [false, true]) for (const size of [menu, { w: 560, h: 420 }]) for (let x = -20; x <= 620; x += 40) for (let y = -20; y <= 520; y += 45) {
    const at = within({ x, y }, size, { w: 600, h: 500 }, left)
    assert.ok(at.x >= 6 && at.y >= 6 && at.x + size.w <= 594 && at.y + size.h <= 494, `${x},${y} ${JSON.stringify(at)}`)
  }
})
test('one that is taller than the window starts at its top', () => assert.deepEqual(within({ x: 40, y: 200 }, { w: 200, h: 900 }, room), { x: 40, y: 6 }))
