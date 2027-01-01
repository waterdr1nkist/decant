// Saving an edit as a file, and opening it again. What's in the file is in project.ts.
import { open as choose, save as saveAs } from '@tauri-apps/plugin-dialog'
import { tick } from 'svelte'
import { t } from '../lang/index.svelte'
import { api, fileName, folderOf } from '../lib/api'
import { app, say, show, unsay } from '../lib/app.svelte'
import { settings } from '../lib/settings.svelte'
import { drafts } from './drafts.svelte'
import { cut, mix, type Edit } from './edit.svelte'
import { files, read, relink, write } from './project'

const KIND = () => [{ name: t('Decant project'), extensions: ['decant'] }]
class Projects {
  /** What the editor has to ask before it can go on. 'lost' is a file that isn't where it was. */
  question = $state.raw<{ about: 'lost' | 'replace'; name: string; answer: (v: string) => void } | null>(null)
  async #ask(about: 'lost' | 'replace', name = '') {
    const v = await new Promise<string>((answer) => (this.question = { about, name, answer }))
    this.question = null
    return v
  }

  async save(edit: Edit, as = false) {
    if (edit.empty) return
    const first = edit.source(edit.clips[0].path), name = first.name.replace(/\.[^.]+$/, '')
    let file = as ? null : edit.file
    if (!file) {
      file = await saveAs({ defaultPath: edit.file ?? `${folderOf(first.path)}\\${name}.decant`, filters: KIND() })
      if (!file) return
      if (!/\.decant$/i.test(file)) file += '.decant'
    }
    const at = file
    try {
      await api.writeText(at, write({ kind: edit.kind, name, ...edit.pack(), even: edit.even, ...(edit.kind === 'sound' && { fadeIn: settings.sound.fadeIn, fadeOut: settings.sound.fadeOut }) }))
      edit.file = at
      this.#used(at)
      say('Project saved.', false, { label: 'Show', go: () => void api.reveal(at).catch((e) => say(String(e), true)) })
    } catch (e) { say(String(e), true) }
  }

  async browse() {
    const file = await choose({ filters: KIND() })
    if (file) await this.open(file)
  }
  async open(file: string) {
    let p
    try { p = read(await api.readProject(file)) } catch (e) { return say(String(e), true) }
    if (p === 'newer') return say('This project was made with a newer version of Decant. Update Decant to open it.', true)
    if (!p) return say(`${fileName(file)} isn’t a Decant project, or it’s damaged.`, true)
    const edit = p.kind === 'video' ? cut : mix
    show(p.kind)
    await tick()
    // What's on the timeline is kept as an unfinished edit, unless somebody has turned that off.
    if (edit.worth && !settings.drafts && (await this.#ask('replace')) !== 'ok') return
    drafts.flush()

    // Files that were moved along with the project are beside it. For the rest, where one of them was found is a good place to look.
    const found: Record<string, string> = {}
    const missing = async (paths: string[]) => { const there = await api.stillThere(paths); return paths.filter((_, i) => !there[i]) }
    const look = async (folder: string, lost: string[]) => {
      const gone = new Set(await missing(lost.map((l) => `${folder}\\${fileName(l)}`)))
      for (const l of lost) { const at = `${folder}\\${fileName(l)}`; if (!gone.has(at)) found[l] = at }
      return lost.filter((l) => !found[l])
    }
    let lost = await missing(files(p))
    if (lost.length) lost = await look(folderOf(file), lost)
    while (lost.length) {
      const [one] = lost, choice = await this.#ask('lost', p.names[one] ?? fileName(one))
      if (!choice) return
      if (choice === 'without') { lost = lost.slice(1); continue }
      const at = await choose({ title: p.names[one] ?? fileName(one), filters: [{ name: t('Supported files'), extensions: [...new Set([...(app.about?.videos ?? ['mp4']), ...(app.about?.sounds ?? ['mp3'])])] }] })
      if (!at) continue
      found[one] = at
      lost = await look(folderOf(at), lost.slice(1))
    }

    const slow = setTimeout(() => say('Opening project'), 500)
    const gone = await edit.resume({ id: 0, ...relink(p, found) }).finally(() => { clearTimeout(slow); unsay('Opening project') })
    if (gone?.all) return say(`Can’t find ${gone.names[0]}. Put it back, or connect the drive it’s on, then try again.`, true)
    if (p.even !== undefined) edit.even = p.even
    if (p.kind === 'sound') Object.assign(settings.sound, { fadeIn: p.fadeIn ?? 0, fadeOut: p.fadeOut ?? 0 })
    // Saving over it would lose what couldn't be found.
    if (gone) say(`Some files are missing, so they were left out: ${gone.names.join(', ')}`, true)
    else edit.file = file
    this.#used(file)
  }
  /** For the list of recent files on the taskbar. */
  #used(path: string) { if (settings.remember) settings.projects = [{ path, at: Date.now() }, ...settings.projects.filter((p) => p.path !== path)].slice(0, 8) }
}
export const projects = new Projects()
