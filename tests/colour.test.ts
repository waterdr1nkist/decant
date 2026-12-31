import assert from 'node:assert/strict'
import { test } from 'node:test'
import { against, apca, contrast, fit, fromHex, hex, lch, most, veil } from '../src/look/colour.ts'

const near = (a: number, b: number, by: number) => assert.ok(Math.abs(a - b) <= by, `${a} should be about ${b}`)

test('OKLCH matches published values', () => {
  for (const [s, l, c, h] of [['#ff0000', 0.62796, 0.25768, 29.23], ['#00ff00', 0.86644, 0.29483, 142.5], ['#0000ff', 0.45201, 0.31321, 264.05], ['#808080', 0.59987, 0, 0]] as const) {
    const got = lch(s)
    near(got[0], l, 0.0005); near(got[1], c, 0.0005); if (c) near(got[2], h, 0.05)
  }
})
test('every colour survives the trip there and back', () => {
  for (let n = 0; n < 0xffffff; n += 40009) { const s = `#${n.toString(16).padStart(6, '0')}`; const back = fromHex(hex(lch(s))), was = fromHex(s); back.forEach((v, i) => near(v, was[i], 1)) }
})
test('a colour no screen can show gives up strength, not hue or lightness', () => {
  const [l, c, h] = fit([0.7, 0.4, 150])
  assert.equal(l, 0.7); assert.equal(h, 150); assert.ok(c < 0.4 && c > 0.15)
  near(most(0.7, 150), c, 0.0001)
})
test('contrast matches the reference numbers', () => {
  assert.equal(contrast('#000000', '#ffffff'), 21)
  near(contrast('#777777', '#ffffff'), 4.48, 0.01)
  near(apca('#888888', '#ffffff'), 63.056, 0.01); near(apca('#ffffff', '#888888'), -68.541, 0.01)
  near(apca('#112233', '#ddeeff'), 91.668, 0.01); near(apca('#ddeeff', '#112233'), -93.068, 0.01)
})
test('against() reaches the contrast asked for and stops there', () => {
  for (const back of ['#ffffff', '#f4f1ea', '#1b1f22', '#000000']) for (const h of [20, 90, 150, 260, 330]) for (const want of [3, 4.5, 7]) {
    const got = contrast(hex(against([0.6, 0.14, h], [back], want)), back)
    assert.ok(got >= want, `${back} ${h} ${want} gave ${got}`)
    if (contrast(hex([0.6, 0.14, h]), back) < want) assert.ok(got < want + 0.35, `${back} ${h} ${want} went too far: ${got}`)
  }
})
test('veil adds the see-through part', () => assert.equal(veil('#102030', 0.5), '#10203080'))
