import assert from 'node:assert/strict'
import { test } from 'node:test'
import { fitIn, pack, TARGETS, unpack, type Bundle } from '../src/lib/share.ts'
import type { Recipe } from '../src/lib/steps.ts'

const discord = { name: 'Discord', mode: 'size' as const, mb: 10, quality: 70, maxHeight: 1080, hevc: false }, other = { ...discord, name: 'Other' }
const share: Recipe = { id: '1', name: 'Share', steps: [{ do: 'convert', target: 'mp4' }, { do: 'compress', preset: 'Discord' }, { do: 'clean' }] }
const can = { shrinkable: ['mp4', 'jpg', 'pdf'], cleanable: ['mp4', 'jpg', 'docx'] }
const why = (change: (o: any) => void) => { const o = JSON.parse(pack([share], [discord])); change(o); const r = unpack(JSON.stringify(o), can); return 'trouble' in r ? r.trouble : '' }

test('a recipe comes back as it was, with only the presets it uses', () => {
  assert.deepEqual(unpack(pack([share], [discord, other]), can), { recipes: [{ name: 'Share', steps: share.steps }], presets: [discord] })
  for (const target of TARGETS) assert.ok(!('trouble' in unpack(pack([{ ...share, steps: [{ do: 'convert', target }] }], []), can)), target)
})
test('steps and formats that aren’t known are turned away by name', () => {
  assert.equal(why((o) => (o.recipes[0].steps[0] = { do: 'format-disk' })), 'This recipe has a step Decant doesn’t know: format-disk.')
  assert.equal(why((o) => (o.recipes[0].steps[0].target = 'exe')), 'This recipe converts to exe, which Decant can’t make.')
  assert.equal(why((o) => (o.recipes[0].steps[0].target = '../../x')), 'This recipe converts to ../../x, which Decant can’t make.')
  assert.match(why((o) => (o.recipes[0].steps[0] = { do: 'toString' })), /doesn’t know/)
  assert.match(why((o) => (o.presets = [])), /preset that isn’t in the file/)
  assert.equal(why((o) => (o.recipes[0].steps = [{ do: 'convert', target: 'txt' }, { do: 'compress', preset: 'Discord' }])), 'Step 2 can’t use what the step before it makes.')
  assert.match(why((o) => (o.decantRecipe = 2)), /newer version/)
})
test('anything else that’s odd is turned away as a whole', () => {
  const odd: ((o: any) => void)[] = [(o) => (o.run = 'x'), (o) => (o.recipes[0].id = '1'), (o) => (o.recipes[0].steps[2].then = 'x'), (o) => (o.recipes[0].steps[0].args = '-y'), (o) => (o.recipes = []), (o) => (o.recipes[0].steps = []), (o) => o.recipes[0].steps.push({ do: 'clean' }),
    (o) => (o.recipes[0].name = ''), (o) => (o.recipes[0].name = 'x'.repeat(41)), (o) => (o.recipes[0].name = 'a\nb'), (o) => (o.presets[0].mb = -1), (o) => (o.presets[0].mode = 'x'), (o) => (o.presets[0].maxHeight = 10.5), (o) => (o.presets[0].extra = 1), (o) => o.presets.push(o.presets[0]), (o) => (o.recipes = Array(51).fill(o.recipes[0])), (o) => (o.decantRecipe = 0)]
  for (const change of odd) assert.equal(why(change), 'This isn’t a Decant recipe.', String(change))
  for (const text of ['', '{', '[]', 'null', '{}', '{"decant":1}']) assert.ok('trouble' in unpack(text), text)
})
test('names that are taken are made free, and a preset that does the same isn’t added again', () => {
  const b = unpack(pack([share], [discord]), can) as Bundle
  assert.deepEqual(fitIn(b, { recipes: [], presets: [discord] }), { recipes: b.recipes, presets: [] })
  const got = fitIn(b, { recipes: [share], presets: [{ ...discord, mb: 50 }] })
  assert.notEqual(got.presets[0].name, 'Discord')
  assert.notEqual(got.recipes[0].name, 'Share')
  assert.deepEqual(got.recipes[0].steps[1], { do: 'compress', preset: got.presets[0].name })
  assert.equal(got.presets[0].mb, 10)
})
