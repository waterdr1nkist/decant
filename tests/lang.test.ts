import assert from 'node:assert/strict'
import { readdirSync, readFileSync } from 'node:fs'
import { test } from 'node:test'
import { fill, finder, form, type Words } from '../src/lang/phrase.ts'

const read = (l: string): Words => JSON.parse(readFileSync(new URL(`../src/lang/${l}.json`, import.meta.url), 'utf8'))
const say = (l: string, words: Words, text: string) => {
  const hit = finder(words)(text)
  return hit && fill(form(hit.say, hit.parts, new Intl.PluralRules(l))!, hit.parts, (p) => p)
}

test('a sentence with two numbers counts the right one', () => {
  const photos = (n: number, all: number) => `Saving ${n} of ${all} photos. The others have no changes.`
  const [de, pl, pt] = ['de', 'pl', 'pt-BR'].map(read)
  assert.match(say('de', de, photos(1, 20))!, /^1 von 20 Fotos wird gespeichert\./)
  assert.match(say('de', de, photos(3, 20))!, /^3 von 20 Fotos werden gespeichert\./)
  assert.match(say('pl', pl, photos(1, 20))!, /^Zapisywanie 1 z 20 zdjęć\./)
  assert.match(say('pl', pl, photos(3, 22))!, /^Zapisywanie 3 z 22 zdjęć\./)
  assert.match(say('pt-BR', pt, photos(1, 20))!, /^Salvando 1 de 20 fotos\./)
})
test('without being told, it’s the first whole number that’s counted', () => {
  const words: Words = { '{}: {} files of {}': { one: 'one {} {} {}', other: 'more {} {} {}' } }
  assert.equal(say('en', words, 'a.txt: 1 files of 9'), 'one a.txt 1 9')
  assert.equal(say('en', words, '1.5: 2 files of 1'), 'more 1.5 2 1')
  // A gap that turns out to be words can't be counted.
  assert.equal(say('en', { '{} of {}': { by: 2, one: 'one {} {}', other: 'more {} {}' } }, '1 of them'), 'one 1 them')
})
test('the longest sentence wins, and signs mean themselves', () => {
  const words: Words = { '{} files': 'F {}', '{} files (of {})': 'O {2} {1}', 'Step {} ({}+).': 'S {} {}' }
  assert.equal(say('en', words, '3 files (of 9)'), 'O 9 3')
  assert.equal(say('en', words, '3 files'), 'F 3')
  assert.equal(say('en', words, 'Step 1 (2+).'), 'S 1 2')
  assert.equal(say('en', words, 'Step 1 (2).'), null)
})
test('every sentence in every language is found by itself', () => {
  for (const f of readdirSync(new URL('../src/lang', import.meta.url)).filter((f) => f.endsWith('.json'))) {
    const words = read(f.slice(0, -5)), find = finder(words)
    for (const k of Object.keys(words)) if (k.includes('{}')) {
      const hit = find(k.replaceAll('{}', '§'))
      assert.ok(hit, `${f}: ${k}`)
      assert.equal(hit.say, words[k], `${f}: ${k}`)
    }
  }
})
