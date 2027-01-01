import assert from 'node:assert/strict'
import { test } from 'node:test'
import { files, read, relink, write, type Project } from '../src/edit/project.ts'

const A = 'C:\\Videos\\talk é.mp4', B = 'D:\\music\\song.mp3'
const project = (): Project => ({
  kind: 'video', name: 'talk', even: true,
  data: {
    clips: [{ id: 1, path: A, start: 0, end: 4, gain: 0, shape: '4:5', crop: { x: 0, y: 0, w: 0.5, h: 1 } }, { id: 2, path: A, start: 6, end: 9.5, gain: -3, shape: 'whole', crop: null }],
    rows: [{ gain: 0, mute: false, keep: 'all' }],
    lanes: [{ id: 3, name: 'song', gain: -6, mute: false, duck: true, keep: 'music ai', items: [{ id: 4, path: B, track: 0, start: 0, end: 7, at: 1.5, gain: 0 }] }], captions: true,
  },
  names: { [A]: 'talk é.mp4', [B]: 'song.mp3' }, words: { [A]: [{ from: 0, to: 1, text: 'Hello.' }] }, split: { [B]: { '0 music ai': 'C:\\x.flac' } },
})

test('a project comes back exactly as it was saved', () => assert.deepEqual(read(write(project())), project()))
test('what is not a project, or is broken, is turned away', () => {
  for (const bad of ['', '{', '[]', '{}', '{"decant":1}', 'null', '{"decant":"1"}']) assert.equal(read(bad), null, bad)
  const broken = (change: (p: any) => void) => { const p = JSON.parse(write(project())); change(p); return read(JSON.stringify(p)) }
  assert.equal(broken((p) => (p.data.clips[0].end = -1)), null)
  assert.equal(broken((p) => (p.data.clips = [])), null)
  assert.equal(broken((p) => (p.data.lanes[0].items[0].at = 'soon')), null)
  assert.equal(broken((p) => (p.data.rows[0].keep = '../../x')), null)
  assert.equal(broken((p) => (p.decant = 2)), 'newer')
  // Words that make no sense are left out, and the edit still opens.
  assert.deepEqual((broken((p) => (p.words[A][0].from = null)) as Project).words, {})
})
test('a clean voice is kept with the track, and a project from before there were any still opens', () => {
  const p = project()
  p.data.rows[0].clean = 'ai 70'; p.data.lanes[0].clean = 'basic 40'
  assert.deepEqual(read(write(p)), p)
  assert.equal('clean' in (read(write(project())) as Project).data.rows[0], false)
  for (const bad of ['loud', 7, null, 'ai 70 && x']) { const q = JSON.parse(write(p)); q.data.rows[0].clean = bad; assert.equal(read(JSON.stringify(q)), null, String(bad)) }
})
test('files that moved are found in their new place everywhere', () => {
  const to = 'E:\\new\\talk é.mp4', p = relink(project(), { [A]: to })
  assert.deepEqual(files(p), [to, B])
  assert.equal(p.words[to][0].text, 'Hello.')
  assert.equal(p.names[to], 'talk é.mp4')
  assert.deepEqual(files(project()), [A, B])
})
test('speed, captions, colours, frames and size are kept, and a project from before there were any is the same as ever', () => {
  const p = project()
  Object.assign(p.data.clips[0], { speed: 0.25, smooth: true })
  Object.assign(p.data, { style: { look: 'pop', place: 'top', size: 1.2, colour: '#00ff00' }, lut: 'C:\\LUTs\\a, b.cube', double: 'ai', enlarge: { times: 2, how: 'basic' } })
  assert.deepEqual(read(write(p)), p)
  for (const k of ['style', 'lut', 'double', 'enlarge']) assert.equal(k in (read(write(project())) as Project).data, false, k)
})
test('a finish that makes no sense is left out and the edit still opens, but a speed has to be one there is', () => {
  const q = JSON.parse(write(project()))
  Object.assign(q.data, { style: { look: 'x' }, lut: 'http://x/a.cube', double: 'yes', enlarge: { times: 9, how: 'ai' } })
  assert.deepEqual(read(JSON.stringify(q)), project())
  for (const speed of [0, -1, 3, 'fast', null]) { const b = JSON.parse(write(project())); b.data.clips[0].speed = speed; assert.equal(read(JSON.stringify(b)), null, String(speed)) }
})
