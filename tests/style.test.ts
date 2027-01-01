import assert from 'node:assert/strict'
import { test } from 'node:test'
import { isLut, LOOKS, PLAIN, styleOf } from '../src/edit/style.ts'

test('how captions look is taken over as it is, or not at all', () => {
  for (const look of Object.keys(LOOKS)) assert.deepEqual(styleOf({ ...PLAIN, look, colour: '#ffe14d' }), { ...PLAIN, look, colour: '#ffe14d' })
  for (const bad of [null, 7, {}, { ...PLAIN, look: 'constructor' }, { ...PLAIN, place: 'left' }, { ...PLAIN, size: 9 }, { ...PLAIN, size: NaN }, { ...PLAIN, size: '1' }, { ...PLAIN, colour: 'red' }, { ...PLAIN, colour: '#fff}{\\fs99' }]) assert.equal(styleOf(bad), null, JSON.stringify(bad))
})
test('a look for the colours is one of Decant’s, or a .cube file on this PC', () => {
  for (const ok of ['warm', 'cool', 'crisp', 'fade', 'C:\\LUTs\\My look, [v2].cube', '\\\\nas\\luts\\x.CUBE']) assert.ok(isLut(ok), ok)
  for (const bad of ['', 'toString', 'x.cube', 'C:\\a.png', 'https://x/a.cube', 7, null]) assert.ok(!isLut(bad), String(bad))
})
