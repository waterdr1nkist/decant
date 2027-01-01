import assert from 'node:assert/strict'
import { test } from 'node:test'
import { filled, fresh, recipesFrom, stuck, unnamed, type Step } from '../src/lib/steps.ts'

const good = { id: '1', name: 'Share', steps: [{ do: 'convert', target: 'mp4' }, { do: 'compress', preset: 'Discord' }, { do: 'clean' }] }
const can = { shrinkable: ['mp4', 'jpg', 'pdf'], cleanable: ['mp4', 'jpg', 'docx'] }

test('recipes come back as they were saved', () => assert.deepEqual(recipesFrom([good]), [good]))
test('one that cannot be read in full is left out, rather than doing something else than it says', () => {
  const bad = [null, 4, { ...good, id: '' }, { ...good, name: 7 }, { ...good, steps: [] }, { ...good, steps: [...good.steps, { do: 'clean' }] }, { ...good, steps: [{ do: 'delete' }] },
    { ...good, steps: [{ do: 'convert', target: '../x' }] }, { ...good, steps: [{ do: 'compress' }] }]
  for (const b of bad) assert.deepEqual(recipesFrom([b]), [], JSON.stringify(b))
  assert.deepEqual(recipesFrom([...bad, good]), [good])
  for (const s of [undefined, null, {}, 'x']) assert.deepEqual(recipesFrom(s), [])
})
test('two with the same id cannot both be meant', () => assert.equal(recipesFrom([good, { ...good, name: 'Other' }]).length, 1))
test('a step that cannot follow the one before it is pointed at', () => {
  const at = (...steps: Step[]) => stuck(steps, can)
  assert.equal(at({ do: 'convert', target: 'mp4' }, { do: 'compress', preset: 'x' }), -1)
  assert.equal(at({ do: 'convert', target: 'txt' }, { do: 'compress', preset: 'x' }), 1)
  assert.equal(at({ do: 'convert', target: 'pdf' }, { do: 'compress', preset: 'x' }, { do: 'clean' }), 2)
  assert.equal(at({ do: 'clean' }, { do: 'compress', preset: 'x' }), -1) // it depends on the file
})
test('every step gets its settings', () => {
  const all = { quality: 80, model: 'base', preset: (n: string) => (n === 'Discord' ? { mb: 10 } : undefined) }
  assert.deepEqual(filled(good.steps as Step[], all), [{ do: 'convert', target: 'mp4', quality: 80, model: 'base' }, { do: 'compress', options: { mb: 10 } }, { do: 'clean' }])
  assert.deepEqual(filled([{ do: 'compress', preset: 'Old' }], all), { gone: 'Old' })
})
test('a new one gets an id and a name of its own', () => {
  assert.equal(fresh([]), '1')
  assert.equal(fresh([{ id: '2' }]), '3')
  assert.equal(unnamed('New recipe', []), 'New recipe')
  assert.equal(unnamed('New recipe', [{ name: 'New recipe' }, { name: 'New recipe 2' }]), 'New recipe 3')
})
