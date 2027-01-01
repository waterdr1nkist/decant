import assert from 'node:assert/strict'
import { test } from 'node:test'
import { choose, letter, nameOf, shared, type Press } from '../src/lib/keynames.ts'

const press = (code: string, mods = '', key = ''): Press => ({ code, key, ctrlKey: mods.includes('c'), altKey: mods.includes('a'), shiftKey: mods.includes('s'), metaKey: mods.includes('w') })
const US = new Map([['Backquote', '`'], ['KeyS', 's'], ['Equal', '='], ['Backslash', '\\'], ['IntlBackslash', '\\']])
const DE = new Map([['Backquote', '^'], ['BracketRight', '+'], ['KeyY', 'z'], ['Backslash', '#'], ['IntlBackslash', '<']])
const FR = new Map([['KeyQ', 'a'], ['Semicolon', 'm'], ['KeyM', ','], ['Digit1', '&']])
const RU = new Map([['Backquote', 'ё'], ['KeyA', 'ф']])

test('the key above Tab works on its own', () => {
  assert.deepEqual(choose(press('Backquote'), US), { keys: '`' })
  assert.deepEqual(choose(press('Backquote', 's', '~'), US), { keys: 'Shift+`' })
  assert.deepEqual(choose(press('Backquote', 'ca'), US), { keys: 'Ctrl+Alt+`' })
  assert.deepEqual(choose(press('Backquote')), { keys: '`' }, 'even when the layout is unknown')
})
test('so do the other keys that are not letters', () => {
  for (const [code, name] of [['F10', 'F10'], ['Insert', 'Ins'], ['PageDown', 'PgDn'], ['ScrollLock', 'ScrLk'], ['Numpad0', 'Num 0'], ['NumpadAdd', 'Num Plus'], ['BracketLeft', '['], ['Slash', '/']])
    assert.deepEqual(choose(press(code), US), { keys: name })
})
test('keys used all the time need Ctrl or Alt, and Shift is not enough', () => {
  for (const code of ['KeyS', 'Digit4', 'Space', 'ArrowUp', 'Enter']) for (const mods of ['', 's']) assert.deepEqual(choose(press(code, mods), US), { hint: 'Add Ctrl or Alt' })
  assert.deepEqual(choose(press('KeyS', 'c'), US), { keys: 'Ctrl+S' })
  assert.deepEqual(choose(press('Space', 'a'), US), { keys: 'Alt+Space' })
})
test('a key that cannot be used says so', () => {
  for (const p of [press('CapsLock'), press('Tab'), press('ContextMenu'), press('F9', 'w'), press('Pause', 'c'), press('IntlBackslash')]) assert.deepEqual(choose(p, US), { hint: 'Choose a different key' })
  assert.deepEqual(choose(press('ControlLeft', 'c', 'Control'), US), { hint: 'Ctrl+' })
})
test('keys are called what is printed on them', () => {
  assert.equal(nameOf(press('Backquote'), DE), '^')
  assert.equal(nameOf(press('BracketRight', 'c'), DE), 'Ctrl+Plus')
  assert.equal(nameOf(press('IntlBackslash'), DE), '<')
  assert.equal(nameOf(press('KeyY', 'c'), DE), 'Ctrl+Z')
  assert.equal(nameOf(press('KeyQ', 'c'), FR), 'Ctrl+A')
  assert.equal(nameOf(press('Semicolon', 'c'), FR), 'Ctrl+M')
  assert.equal(nameOf(press('KeyM', 'c'), FR), 'Ctrl+,')
  assert.equal(nameOf(press('Digit1', 'c'), FR), 'Ctrl+1')
  assert.equal(nameOf(press('KeyA', 'c'), RU), 'Ctrl+A')
  assert.equal(nameOf(press('Backquote'), RU), 'ё')
})
test('only keys with another job are shared with other apps', () => {
  for (const k of ['`', 'Shift+`', 'Ins', 'Num 0', '/', 'Ctrl+Num *']) assert.ok(shared(k), k)
  for (const k of ['F10', 'Shift+F9', 'Ctrl+`', 'Alt+Ins', 'Pause', 'ScrLk', 'Ctrl+Alt+F10']) assert.ok(!shared(k), k)
})

test('Ctrl+V is the V key, whatever it types', () => {
  const of = (key: string, code: string) => letter({ key, code })
  assert.equal(of('v', 'KeyV'), 'v')
  assert.equal(of('V', 'KeyV'), 'v', 'Caps Lock')
  assert.equal(of('м', 'KeyV'), 'v', 'Russian')
  assert.equal(of('a', 'KeyQ'), 'a', 'French keyboards have A where Q is')
  assert.equal(of('ArrowUp', 'ArrowUp'), 'ArrowUp')
  assert.equal(of(',', 'KeyM'), ',', 'French')
})
