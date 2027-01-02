<script lang="ts">
  import { t } from '../lang/index.svelte'
  import { Bold, ChevronDown, Circle, ArrowDown, ArrowUp, Copy, EyeOff, FilePlus2, FileText, Highlighter, ImagePlus, Images, Italic, Lock, LockOpen, Minus, MousePointer2, Pencil, Plus, Printer, Redo2, RotateCw, Save, Search, Signature, Square, Trash2, Type, Undo2, Slash, FileX, X } from '../look/icons'
  import { listen } from '@tauri-apps/api/event'
  import { open, save as saveAs } from '@tauri-apps/plugin-dialog'
  import { onMount, tick } from 'svelte'
  import { lacks } from '../lib/addon'
  import { api, type Edit } from '../lib/api'
  import { context, type Choice } from '../lib/ContextMenu.svelte'
  import { lens } from '../lib/glass'
  import { arrows, ready } from '../lib/menu'
  import { app, say } from '../lib/app.svelte'
  import { beforeClosing } from '../lib/frame.svelte'
  import Ask from '../lib/Ask.svelte'
  import Drop from '../lib/Drop.svelte'
  import InstallOcr from '../lib/InstallOcr.svelte'
  import Page from '../lib/Page.svelte'
  import { settings } from '../lib/settings.svelte'
  import { leftAt } from '../pdf/left'
  import { Editor, type Mode } from '../pdf/editor.svelte'
  import Sheet from '../pdf/Sheet.svelte'
  import { pagesIn } from '../pdf/pages'
  import { letter } from '../lib/keynames'

  const ed = new Editor()
  const doc = $derived(ed.doc)
  let view = $state<HTMLDivElement>()
  let room = $state(700)
  /** How wide the page is. The small pages at the side, and the buttons people need less, make way as it narrows. */
  let span = $state(1200)
  /** Width of the PDF's name, and the narrowest the bar fits beside it. Words are longer in some languages, so that's found out by looking. */
  let name = $state(Infinity), least = $state(0)
  const tight = $derived(span < Math.max(62 * settings.text, least))
  $effect(() => { if (doc && !tight && name < 7 * settings.text) least = span + 1 })
  $effect(() => { void settings.language; void settings.text; void settings.look; void settings.pack; least = 0 })
  /** Null goes by the room there is, until someone says. */
  let pinned = $state<boolean | null>(null)
  const strips = $derived(pinned ?? span >= 46 * settings.text)
  const lockName = $derived(doc?.locked ? 'Change or remove password' : 'Add password')
  /** Height of the floating tools, which take two rows in a narrow window. */
  let bar = $state(42)
  const width = $derived(Math.max(200, Math.min(room - 56, 900)) * ed.zoom)

  // --- opening and saving
  let password = $state('')
  let wrong = $state(false)
  let askPassword = $state<Ask>(), askLeave = $state<Ask>(), askMark = $state<Ask>(), askNumbers = $state<Ask>(), askSign = $state<Ask>()

  async function withPassword<T>(go: (p: string | null) => Promise<T>): Promise<T | null> {
    let p: string | null = null
    wrong = false
    for (;;) {
      try { return await go(p) } catch (e) {
        if (String(e) !== 'needs-password') { say(String(e), true); return null }
        wrong = p !== null
        password = ''
        if ((await askPassword!.ask()) !== 'ok') return null
        p = password
      }
    }
  }
  /** False if the person decided to stay with unsaved work. */
  async function mayLeave() {
    await ed.idle() // and whatever was being drawn is in
    if (!doc?.dirty && !ed.redactions.length) return true
    const a = await askLeave!.ask()
    if (a === 'ok') return await save()
    return a === 'discard'
  }
  async function load(path: string): Promise<boolean> {
    if (!(await mayLeave())) return false
    const d = await withPassword((p) => api.pdf.open(path, p))
    if (!d) return false
    joined = ''
    const last = settings.remember ? leftAt(d.path) : 0
    ed.show(null)
    ed.show(d)
    ed.zoom = 1
    ed.setMode('select')
    view?.scrollTo(0, 0)
    const page = Math.min(last, d.pages.length - 1)
    if (page > 0) { await tick(); ed.current = 0; go(page) }
    return true
  }
  let askJoin = $state<Ask>()
  let many = $state(0)
  /** A PDF made of several. It's saved as a new file, so the first one isn't written over. */
  let joined = ''
  // Each PDF opens at the page it was left on.
  $effect(() => { if (doc && settings.remember) leftAt(doc.path, ed.current) })
  async function several(paths: string[]) {
    const [first, ...rest] = paths
    let a = ''
    if (rest.length) { many = paths.length; a = await askJoin!.ask(); if (!a) return }
    if (!(await load(first)) || a !== 'ok') return
    for (const path of rest) await append(path, doc!.pages.length)
    joined = first
    ed.current = 0
  }
  function saveNow() {
    if (doc!.dirty || ed.typing || ed.busy || ed.drawn || ed.redactions.length) save()
    else say('No changes to save.')
  }
  let askSigned = $state<Ask>()
  /** The signed PDF the person has agreed to change. */
  let unsign = ''
  let askPending = $state<Ask>()
  /** Marking something doesn't remove it yet, and a saved PDF would still have it. False if the person decided not to save. */
  async function settled() {
    if (!ed.redactions.length) return true
    const a = await askPending!.ask()
    return a === 'ok' ? redact() : a === 'plain'
  }
  async function save(): Promise<boolean> {
    if (!(await settled())) return false
    if (doc?.signed && unsign !== doc.path) {
      const a = await askSigned!.ask()
      if (a === 'ok') return copy()
      if (a !== 'over') return false
      unsign = doc.path
    }
    return joined === doc?.path ? copy(' (joined).pdf') : write()
  }
  async function write(): Promise<boolean> { return doc ? ed.save(doc.path).then((ok) => { if (ok) say('Saved'); return ok }) : false }
  const saveCopy = async () => (await settled()) && copy()
  async function copy(ending = ' (edited).pdf') {
    const path = await saveAs({ defaultPath: doc!.path.replace(/(\.pdf)?$/i, ending), filters: [{ name: 'PDF', extensions: ['pdf'] }] })
    if (!path || !(await ed.save(path))) return false
    say('Saved')
    return true
  }

  // --- finding text
  let finding = $state(false), what = $state(''), looked = $state('')
  /** What's looked for: the words that are typed, or everything of one kind. */
  let kind = $state('text'), unread = $state('')
  const KINDS: [string, string][] = [['text', 'Text'], ['email', 'Email addresses'], ['phone', 'Phone numbers'], ['card', 'Credit cards'], ['id', 'ID numbers'], ['custom', 'Regular expression']]
  const typed = $derived(kind === 'text' || kind === 'custom')
  let box = $state<HTMLInputElement>()
  async function find() {
    finding = true
    await tick()
    box?.focus()
    box?.select()
  }
  function endFind() { finding = false; looked = unread = ''; ed.hits = [] }
  $effect(() => {
    const text = typed ? what.trim() : '', on = finding && !!doc, of = kind, key = `${of} ${text}` // and again whenever the PDF changes
    if (!on || (typed && !text)) { ed.hits = []; looked = unread = ''; return }
    let gone = false
    const wait = setTimeout(() => api.pdf.find(text, of === 'text' ? null : of).then((hits) => {
      if (gone) return
      const fresh = looked !== key
      ed.hits = hits
      looked = key
      unread = ''
      if (fresh) { ed.hit = Math.max(0, hits.findIndex((h) => h.page >= ed.current)); look(0) } else ed.hit = Math.min(ed.hit, Math.max(0, hits.length - 1))
    }, (e) => { if (!gone) { ed.hits = []; looked = ''; unread = String(e) } }), 180)
    return () => { gone = true; clearTimeout(wait) }
  })
  /** Goes to the next place it's found, or the one before. */
  function look(by: number) {
    if (!ed.hits.length || !view) return
    ed.hit = (ed.hit + by + ed.hits.length) % ed.hits.length
    const h = ed.hits[ed.hit], page = view.querySelector(`[data-page="${h.page}"]`)
    if (!page) return
    const r = page.getBoundingClientRect(), v = view.getBoundingClientRect(), a = h.areas[0]
    const y = r.top + a.y * r.height - v.top, x = r.left + a.x * r.width - v.left
    if (y < bar + 40 || y > v.height - 80) view.scrollTop += y - v.height / 3
    if (x < 20 || x > v.width - 80) view.scrollLeft += x - v.width / 3
    ed.current = h.page
  }
  function markFound() {
    // A little wider than the letters, so nothing of them shows at the edges.
    ed.redactions.push(...ed.hits.flatMap((h) => h.areas.map((a) => ({ page: h.page, area: { x: a.x - 0.002, y: a.y - 0.002, w: a.w + 0.004, h: a.h + 0.004 } }))))
    endFind()
    ed.setMode('redact')
  }

  // --- printing
  /** Which of how many pages is being got ready, and whether that should stop. */
  let printing = $state<{ n: number; of: number; stop: boolean } | null>(null)
  let askPrint = $state<Ask>()
  let which = $state<'all' | 'current' | 'picked' | 'some'>('all')
  let range = $state(''), unclear = $state(false)
  /** Hundreds of pages are a lot of pictures, so only the ones needed are made. */
  async function choosePages(): Promise<number[]> {
    const count = doc!.pages.length, every = doc!.pages.map((_, i) => i)
    if (count === 1) return every
    which = ed.picked.length > 1 ? 'picked' : which === 'picked' ? 'all' : which
    unclear = false
    for (;;) {
      if ((await askPrint!.ask()) !== 'ok') return []
      if (which === 'all') return every
      if (which === 'current') return [ed.current]
      if (which === 'picked') return target
      const some = pagesIn(range, count)
      if (some) return some
      unclear = true
    }
  }
  async function print() {
    if (printing || !doc) return
    await ed.idle()
    const wanted = await choosePages()
    if (!wanted.length || !doc) return
    printing = { n: 1, of: wanted.length, stop: false }
    const pages = wanted.map((i) => doc!.pages[i]), sheet = document.createElement('div'), sizes = document.createElement('style')
    sheet.className = 'printed'
    const all = new Map(pages.map((p) => [`p${Math.round(p.w)}x${Math.round(p.h)}`, p]))
    sizes.textContent = [...all].map(([n, p]) => `@page ${n} { size: ${p.w}pt ${p.h}pt; margin: 0 }`).join('\n')
    const urls: string[] = []
    try {
      for (const [i, p] of pages.entries()) {
        if (printing.stop) return
        printing.n = i + 1
        const img = new Image()
        // Sharp enough for paper, and lighter when there are hundreds of pages.
        urls.push(img.src = URL.createObjectURL(new Blob([await api.pdf.render(wanted[i], Math.round((Math.min(p.w, 1700) / 72) * (pages.length > 60 ? 150 : 220)))], { type: 'image/png' })))
        img.style.cssText = `page: p${Math.round(p.w)}x${Math.round(p.h)}; width: ${p.w}pt; height: ${p.h - 0.5}pt`
        await img.decode()
        sheet.append(img)
      }
      if (printing.stop) return
      document.head.append(sizes)
      document.body.append(sheet)
      window.print()
    } catch (e) { say(`Couldn’t print. ${e}`, true) } finally {
      sizes.remove(); sheet.remove(); urls.forEach(URL.revokeObjectURL)
      printing = null
    }
  }
  async function close() { if (await mayLeave()) { await api.pdf.close(); ed.show(null); unable = '' } }

  $effect(() => {
    if (app.view !== 'pdf' || !app.incoming.length) return
    const paths = app.incoming
    app.incoming = []
    const pdfs = paths.filter((p) => /\.pdf$/i.test(p)), pics = paths.filter((p) => /\.(png|jpe?g|webp|bmp|gif)$/i.test(p))
    if (doc && pics.length && !pdfs.length) place(pics[0])
    else if (pdfs.length) several(pdfs)
    else say('Only PDFs open here. Use Convert to make a PDF from other files.', true)
  })
  $effect(() => { app.unsaved = !!doc && (doc.dirty || ed.drawn || ed.redactions.length > 0) })

  // --- passwords and scans
  let askLock = $state<Ask>()
  let secret = $state({ first: '', again: '' })
  let mismatch = $state(false)
  async function lock() {
    mismatch = false
    for (;;) {
      secret = { first: '', again: '' }
      const a = await askLock!.ask()
      if (a === 'off') { if (await ed.lock(null)) say('The password will be removed when you save.'); return }
      if (a !== 'ok') return
      mismatch = secret.first !== secret.again
      if (mismatch) continue
      if (await ed.lock(secret.first)) say('The password will be added when you save.')
      return
    }
  }
  let reading = $state<[number, number] | null>(null)
  let stopping = $state(false)
  /** Windows has nothing to read text with, which the add-on is for. */
  let unable = $state('')
  async function readScans() {
    if (reading) return
    unable = ''
    reading = [0, doc!.pages.length]
    stopping = false
    const ok = await ed.readScans('scans', (trouble) => { if (lacks(trouble)) unable = trouble; return !!unable })
    reading = null
    if (ok) { ed.setMode('select'); say('Text recognised. You can now select, copy and search it. Save to keep it.') }
  }

  onMount(() => {
    listen<[number, number]>('reading', (e) => { if (reading) reading = e.payload })
    beforeClosing(async () => {
      await ed.idle()
      if (!doc?.dirty && !ed.redactions.length) return true
      app.view = 'pdf'
      await tick()
      return mayLeave()
    })
  })

  // --- things that go on a page
  async function place(path: string | null, data: string | null = null) {
    const url = data ?? null
    const p = doc!.pages[ed.current]
    let ratio = 1
    if (url) {
      const img = new Image()
      img.src = url
      await img.decode()
      ratio = img.naturalWidth / img.naturalHeight
    } else ratio = await probeRatio(path!)
    let w = data ? 0.3 : 0.5, h = (w * p.w) / ratio / p.h
    if (h > 0.6) { w *= 0.6 / h; h = 0.6 }
    const page = ed.current
    if (await ed.edit({ op: 'addImage', page, area: { x: 0.5 - w / 2, y: 0.5 - h / 2, w, h }, path, data })) {
      ed.setMode('select')
      const item = (await ed.items(page)).findLast((i) => i.type === 'image')
      if (item) ed.selection = { page, item: item as never }
      say('Drag to move. Drag a corner to resize.')
    }
  }
  const probeRatio = (path: string) => api.pictureSize(path).then(([w, h]) => w / h || 1, () => 1)
  async function pickImage() {
    const p = await open({ filters: [{ name: t('Images'), extensions: ['png', 'jpg', 'jpeg', 'webp', 'bmp', 'gif'] }] })
    if (p) place(p)
  }

  // --- signature pad
  let pad = $state<HTMLCanvasElement>()
  let inked = $state(false)
  let pen: [number, number] | null = null
  function sign(e: PointerEvent) {
    const c = pad!.getContext('2d')!, r = pad!.getBoundingClientRect()
    const p: [number, number] = [((e.clientX - r.left) * pad!.width) / r.width, ((e.clientY - r.top) * pad!.height) / r.height]
    if (e.type === 'pointerdown') { pad!.setPointerCapture(e.pointerId); pen = p }
    if (!pen || !(e.buttons & 1)) { pen = null; return }
    c.lineWidth = 6; c.lineCap = 'round'; c.strokeStyle = '#14213d'
    c.beginPath(); c.moveTo(...pen); c.lineTo(...p); c.stroke()
    pen = p
    inked = true
  }
  const wipe = () => { pad!.getContext('2d')!.clearRect(0, 0, pad!.width, pad!.height); inked = false }
  /** Cuts off the empty space around the signature. */
  function trimmed() {
    const { width: w, height: h } = pad!, px = pad!.getContext('2d')!.getImageData(0, 0, w, h).data
    let l = w, t = h, r = 0, b = 0
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) if (px[(y * w + x) * 4 + 3]) { l = Math.min(l, x); r = Math.max(r, x); t = Math.min(t, y); b = Math.max(b, y) }
    const out = document.createElement('canvas')
    out.width = r - l + 1; out.height = b - t + 1
    out.getContext('2d')!.drawImage(pad!, -l, -t)
    return out.toDataURL('image/png')
  }
  async function signature() {
    if (pad) wipe()
    const a = await askSign!.ask()
    if (a === 'saved') place(null, settings.signature)
    else if (a === 'ok' && inked) { settings.signature = trimmed(); place(null, settings.signature) }
  }

  // --- pages
  const target = $derived(ed.picked.length ? [...ed.picked].sort((a, b) => a - b) : [ed.current])
  let menu = $state<HTMLElement>(), others = $state<HTMLElement>()
  let mark = $state({ text: 'DRAFT', color: '#808080', opacity: 25 })
  let numbers = $state({ start: 1, position: 'center' })
  const act = (f: () => unknown) => () => { menu?.hidePopover(); others?.hidePopover(); f() }
  async function addPdf() {
    const picked = await open({ multiple: true, filters: [{ name: 'PDF', extensions: ['pdf'] }] })
    let at = Math.max(...target) + 1
    for (const path of picked ?? []) at += await append(path, at)
  }
  /** Returns how many pages that added. */
  async function append(path: string, at: number) {
    await ed.idle()
    const before = doc!.pages.length
    const added = await withPassword(async (password) => { const d = await api.pdf.edit({ op: 'addPdf', at, path, password } as Edit); ed.show(d); return d })
    return added ? added.pages.length - before : 0
  }
  async function extract() {
    await ed.idle()
    const pages = target
    const path = await saveAs({ defaultPath: doc!.path.replace(/(\.pdf)?$/i, pages.length === 1 ? ` (page ${pages[0] + 1}).pdf` : ' (pages).pdf'), filters: [{ name: 'PDF', extensions: ['pdf'] }] })
    if (path) api.pdf.extract(pages, path).then(() => say(pages.length === 1 ? 'Saved the page to a new PDF' : `Saved ${pages.length} pages to a new PDF`), (e) => say(String(e), true))
  }
  async function split() {
    await ed.idle()
    const dir = await open({ directory: true, title: t('Choose a folder for the pages') })
    if (dir) api.pdf.split(dir).then((f) => { say(`Saved ${f.length} PDFs`); api.reveal(f[0]) }, (e) => say(String(e), true))
  }
  /** A PDF can't have no pages, so removing the last ones means taking the whole PDF out. */
  const all = $derived(!!doc && target.length >= doc.pages.length)
  const remove = () => all ? close() : ed.edit({ op: 'deletePages', pages: target }).then((ok) => { if (ok) ed.picked = [] })
  const turn = () => ed.edit({ op: 'rotate', pages: target, degrees: 90 })
  /** A thumbnail's menu. It's about the pages that are picked, if this is one of them. */
  const choices = (i: number) => (): Choice[] => {
    if (!ed.picked.includes(i)) { ed.picked = [i]; go(i) }
    const n = target.length
    return [
      { label: n > 1 ? `Rotate ${n} pages` : 'Rotate page', icon: RotateCw, go: turn }, { label: n > 1 ? `Extract ${n} pages…` : 'Extract page…', icon: FileText, go: extract },
      ...(n > 1 ? [] : [{ label: 'Move up', icon: ArrowUp, off: i === 0, go: () => shift(i, i - 1) }, { label: 'Move down', icon: ArrowDown, off: i === doc!.pages.length - 1, go: () => shift(i, i + 1) }]),
      null, { label: 'Add pages from another PDF…', icon: FilePlus2, go: addPdf }, { label: 'Add blank page', icon: Plus, go: addBlank },
      null, { label: all ? 'Close PDF' : n > 1 ? `Delete ${n} pages` : 'Delete page', icon: Trash2, go: remove },
    ]
  }
  const addBlank = () => ed.edit({ op: 'addBlank', at: Math.max(...target) + 1 })
  const shift = (from: number, to: number) => ed.edit({ op: 'movePage', from, to }).then((ok) => { if (ok) ed.picked = [to] })
  async function redact() {
    const by = Map.groupBy($state.snapshot(ed.redactions), (r) => r.page)
    if (!(await ed.edit({ op: 'redactMany', pages: [...by].map(([page, rs]) => ({ page, areas: rs.map((r) => r.area) })) }))) return false
    ed.redactions = []
    ed.setMode('select')
    return true
  }

  // Thumbnails: click to go, Ctrl or Shift to pick several, drag to reorder.
  let carry = $state<{ from: number; y: number; to: number; on: boolean } | null>(null)
  let strip = $state<HTMLElement>()
  function press(e: PointerEvent, i: number) {
    if (e.button) return
    if (e.ctrlKey) { ed.picked = ed.picked.includes(i) ? ed.picked.filter((p) => p !== i) : [...ed.picked, i]; return }
    if (e.shiftKey) { const [a, b] = [Math.min(ed.current, i), Math.max(ed.current, i)]; ed.picked = Array.from({ length: b - a + 1 }, (_, n) => a + n); return }
    carry = { from: i, y: e.clientY, to: i, on: false }
    ;(e.currentTarget as Element).setPointerCapture(e.pointerId)
  }
  function carryTo(e: PointerEvent) {
    if (!carry || (!carry.on && Math.abs(e.clientY - carry.y) < 6)) return
    carry.on = true
    const tops = [...strip!.querySelectorAll('.thumb')].map((t) => { const r = t.getBoundingClientRect(); return r.top + r.height / 2 })
    carry.to = tops.filter((t) => t < e.clientY).length
  }
  function release(i: number) {
    const c = carry
    carry = null
    if (!c) return
    if (!c.on) { ed.picked = [i]; go(i); return }
    const to = c.to > c.from ? c.to - 1 : c.to
    if (to !== c.from) void shift(c.from, to)
  }
  // One page up or down glides. Anything further just appears, both the page and its marker.
  let hop = $state(true)
  let was = 0
  $effect.pre(() => { hop = Math.abs(ed.current - was) <= 1; was = ed.current })
  function go(i: number) {
    const far = Math.abs(i - ed.current) > 1
    ed.current = i
    const page = view?.querySelector(`[data-page="${i}"]`)
    if (!view || !page) return
    // Shorter than the browser's own smooth scrolling, and the same time for every page size: it jumps close, then eases in.
    cancelAnimationFrame(moving)
    const from = view.scrollTop
    page.scrollIntoView({ block: 'start', behavior: 'instant' })
    const to = view.scrollTop, start = to - Math.max(-160, Math.min(160, to - from))
    let began = 0
    if (far || to === from || document.documentElement.hasAttribute('data-still')) { moving = 0; return }
    const step = (now: number) => {
      began ||= now
      const t = Math.min(1, (now - began) / 130)
      view?.scrollTo(0, start + (to - start) * (1 - (1 - t) ** 3))
      moving = t < 1 ? requestAnimationFrame(step) : 0
    }
    view.scrollTo(0, start)
    moving = requestAnimationFrame(step)
  }
  let moving = 0
  function scrolled() {
    if (moving) return // the page being gone to is already marked
    const mid = view!.getBoundingClientRect().top + view!.clientHeight / 3
    const at = [...view!.querySelectorAll<HTMLElement>('[data-page]')].findLast((p) => p.getBoundingClientRect().top <= mid)
    if (at) ed.current = Number(at.dataset.page)
  }
  function thumb(node: HTMLElement, i: number) {
    const img = node.firstElementChild as HTMLImageElement
    let held: ReturnType<typeof ed.picture> | undefined
    const o = new IntersectionObserver(([e]) => {
      if (!e.isIntersecting) { held?.done(); held = undefined; img.removeAttribute('src'); return }
      const p = ed.doc?.pages[i]
      if (held || !p) return
      const mine = (held = ed.picture(p.key, i, 200))
      mine.made.then((u) => { if (held === mine) img.src = u }, () => { if (held === mine) held = undefined })
    }, { root: strip, rootMargin: '400px' })
    o.observe(node)
    return () => { o.disconnect(); held?.done(); held = undefined }
  }

  const zoomBy = (k: number) => (ed.zoom = Math.min(4, Math.max(0.25, Math.round(ed.zoom * k * 20) / 20)))
  function keys(e: KeyboardEvent) {
    if (app.view !== 'pdf' || !doc || document.querySelector('dialog[open]')) return
    const typing = (e.target as Element).closest('input, textarea, select')
    const k = letter(e).toLowerCase()
    if (e.ctrlKey) {
      if (k === 's') { e.preventDefault(); if (e.shiftKey) saveCopy(); else saveNow() }
      if (k === 'f') { e.preventDefault(); find() }
      if (k === 'p') { e.preventDefault(); print() }
      if (typing) return
      if (k === 'c' && ed.selection?.item.type === 'text') { navigator.clipboard.writeText(ed.selection.item.text).then(() => say('Text copied'), () => {}) }
      if (k === 'z') { e.preventDefault(); if (e.shiftKey) ed.redo(); else ed.undo() }
      if (k === 'y') { e.preventDefault(); ed.redo() }
      if (k === '=' || k === '+') { e.preventDefault(); zoomBy(1.25) }
      if (k === '-') { e.preventDefault(); zoomBy(0.8) }
      if (k === '0') { e.preventDefault(); ed.zoom = 1 }
      return
    }
    if (typing) return
    if (k === 'delete' || k === 'backspace') { if (ed.selection) ed.remove() }
    else if (k === 'escape') { if (finding) endFind(); else ed.setMode('select') }
    else { const t = MODES.find((m) => m[3].toLowerCase() === k); if (t && !e.altKey) ed.setMode(t[0]) }
  }
  function wheel(e: WheelEvent) { if (e.ctrlKey) { e.preventDefault(); zoomBy(e.deltaY < 0 ? 1.1 : 1 / 1.1) } }
  $effect(() => { const v = view; v?.addEventListener('wheel', wheel, { passive: false }); return () => v?.removeEventListener('wheel', wheel) })

  const MODES: [Mode, string, typeof Type, string][] = [
    ['select', 'Select and edit', MousePointer2, 'V'], ['text', 'Add text', Type, 'T'], ['highlight', 'Highlight', Highlighter, 'H'], ['ink', 'Draw', Pencil, 'D'],
    ['rect', 'Rectangle', Square, 'R'], ['ellipse', 'Oval', Circle, 'O'], ['line', 'Line', Slash, 'L'], ['redact', 'Redact', EyeOff, 'B'],
  ]
  const showText = $derived(ed.mode === 'text' || ed.selection?.item.type === 'text')
  const showInk = $derived(['ink', 'rect', 'ellipse', 'line'].includes(ed.mode))
</script>

<svelte:window onkeydown={keys} />

{#if !doc}
  <Page wide title="Edit PDF">
    <Drop set="pdf" title="Drop a PDF to edit" hint="Edit text, add images and signatures, highlight, fill in forms, redact, and reorder pages." button="Choose PDF" extensions={['pdf']} multiple={false} />
  </Page>
{:else}
  <div class="editor arrive" bind:clientWidth={span}>
    <div class="bar top" data-tauri-drag-region="deep">
      <button class="btn bare icon" title="Page thumbnails" aria-label="Page thumbnails" aria-expanded={strips} aria-controls="pdf-pages" onclick={() => (pinned = !strips)}><Images size={18} /></button>
      <h2 class="clip" title={doc.path} bind:clientWidth={name}>{doc.name}{#if doc.dirty}<span class="dot" title="Unsaved changes"></span>{/if}</h2>
      <button class="btn bare icon" title="Undo (Ctrl+Z)" aria-label="Undo" disabled={!doc.canUndo && !ed.drawn} onclick={() => ed.undo()}><Undo2 size={18} /></button>
      <button class="btn bare icon" title="Redo (Ctrl+Y)" aria-label="Redo" disabled={!doc.canRedo || ed.drawn} onclick={() => ed.redo()}><Redo2 size={18} /></button>
      {#if !tight}<button class="btn bare icon" title={lockName} aria-label={lockName} onclick={lock}>{#if doc.locked}<Lock size={17} />{:else}<LockOpen size={17} />{/if}</button>{/if}
      <button class="btn bare icon" title="Find (Ctrl+F)" aria-label="Find" aria-pressed={finding} onclick={() => (finding ? endFind() : find())}><Search size={17} /></button>
      {#if !tight}<button class="btn bare icon" title="Print (Ctrl+P)" aria-label="Print" disabled={!!printing} onclick={print}><Printer size={17} /></button>{/if}
      <button class="btn" popovertarget="pages-menu" aria-haspopup="menu">Pages</button>
      <div id="pages-menu" class="menu lg-thick" popover role="menu" tabindex="-1" aria-label="Pages" data-tauri-drag-region="false" bind:this={menu} onkeydown={arrows} ontoggle={ready}>
        <button role="menuitem" onclick={act(addPdf)}>Add pages from another PDF…</button>
        <button role="menuitem" onclick={act(addBlank)}>Add blank page</button>
        <button role="menuitem" onclick={act(() => askNumbers!.ask().then((a) => { if (a === 'ok') ed.edit({ op: 'pageNumbers', ...$state.snapshot(numbers) }) }))}>Add page numbers…</button>
        <button role="menuitem" onclick={act(() => askMark!.ask().then((a) => { if (a === 'ok') ed.edit({ op: 'watermark', text: mark.text, color: mark.color, opacity: mark.opacity / 100 }) }))}>Add watermark…</button>
        <button role="menuitem" onclick={act(readScans)}>Make scans searchable (OCR)</button>
        <hr />
        {#if !strips}<button role="menuitem" onclick={act(turn)}>{target.length > 1 ? `Rotate ${target.length} pages` : 'Rotate page'}</button>
        <button role="menuitem" disabled={all} onclick={act(remove)}>{target.length > 1 ? `Delete ${target.length} pages` : 'Delete page'}</button>{/if}
        <button role="menuitem" onclick={act(extract)}>{target.length > 1 ? `Extract ${target.length} pages…` : 'Extract page…'}</button>
        <button role="menuitem" disabled={doc.pages.length < 2} onclick={act(split)}>Split into single pages…</button>
      </div>
      {#if tight}
        <button class="btn" popovertarget="more-menu" aria-haspopup="menu" aria-label="More">More<ChevronDown size={14} /></button>
        <div id="more-menu" class="menu lg-thick" popover role="menu" tabindex="-1" aria-label="More" data-tauri-drag-region="false" bind:this={others} onkeydown={arrows} ontoggle={ready}>
          <button role="menuitem" title="Save a copy (Ctrl+Shift+S)" onclick={act(saveCopy)}><Copy size={16} />Save a copy</button>
          <button role="menuitem" title="Print (Ctrl+P)" disabled={!!printing} onclick={act(print)}><Printer size={16} />Print</button>
          <button role="menuitem" onclick={act(lock)}>{#if doc.locked}<Lock size={16} />{:else}<LockOpen size={16} />{/if}{lockName}</button>
          <hr />
          <button role="menuitem" title="Close PDF. The file isn’t deleted." onclick={act(close)}><FileX size={16} />Close PDF</button>
        </div>
      {:else}<button class="btn" title="Save a copy (Ctrl+Shift+S)" aria-label="Save a copy" onclick={saveCopy}><Copy size={15} /><span>Save a copy</span></button>{/if}
      <button class="btn pour" title="Save (Ctrl+S)" aria-label="Save" onclick={saveNow}><Save size={16} /><b>Save</b></button>
      {#if !tight}<button class="btn" title="Close PDF. The file isn’t deleted." aria-label="Close PDF" onclick={close}><FileX size={16} /><span>Close PDF</span></button>{/if}
    </div>
    {#if ed.mode === 'redact' || ed.redactions.length}
      <div class="notice care" role="status">
        <span>Draw a box over anything you want to redact, and click a box to remove it. Those pages are turned into images, so the hidden text can’t be copied or recovered.</span>
        <button class="btn" onclick={() => { ed.redactions = []; ed.setMode('select') }}>Cancel</button>
        <button class="btn pour" disabled={!ed.redactions.length || ed.busy} onclick={redact}>{ed.redactions.length === 1 ? 'Redact 1 area' : ed.redactions.length ? `Redact ${ed.redactions.length} areas` : 'Redact'}</button>
      </div>
    {/if}
    {#if reading}<div class="notice" role="status"><span class="num">Recognising text, page {Math.max(1, reading[0])} of {reading[1]}</span><button class="btn" disabled={stopping} onclick={() => { stopping = true; api.cancelJob('scans') }}>Cancel</button></div>{/if}
    {#if unable}<div class="notice care" role="alert"><span>{t(unable)}</span><button class="btn" onclick={() => (unable = '')}>Cancel</button><InstallOcr then={readScans} /></div>{/if}
    {#if printing}<div class="notice" role="status"><span class="num">Preparing page {printing.n} of {printing.of} to print</span><button class="btn" disabled={printing.stop} onclick={() => (printing!.stop = true)}>Cancel</button></div>{/if}
    <div class="work">
      {#if strips}<div class="side" id="pdf-pages">
        <div class={['strip glide ring', { hop }]} bind:this={strip}>
          {#each doc.pages as p, i (p.key)}
            {#if carry?.on && carry.to === i}<div class="gap"></div>{/if}
            <button class={['thumb', { on: ed.current === i, picked: ed.picked.includes(i), carried: carry?.on && carry.from === i }]} aria-label="Page {i + 1}" aria-current={ed.current === i ? 'page' : undefined}
              onpointerdown={(e) => press(e, i)} onpointermove={carryTo} onpointerup={() => release(i)} onpointercancel={() => (carry = null)}
              onkeydown={(e) => { if (e.key === 'Enter') { ed.picked = [i]; go(i) } }} {@attach context(choices(i))}>
              <span class={['mini', { here: ed.current === i }]} style="aspect-ratio:{p.w}/{p.h}" {@attach (n) => thumb(n, i)}><img alt="" draggable="false" /></span><span class="num">{i + 1}</span>
            </button>
          {/each}
          {#if carry?.on && carry.to === doc.pages.length}<div class="gap"></div>{/if}
        </div>
        <div class="pageacts">
          <button class="btn bare icon" title={target.length > 1 ? `Rotate ${target.length} pages` : 'Rotate page'} aria-label="Rotate page" onclick={turn}><RotateCw size={17} /></button>
          <button class="btn bare icon" title="Add pages from another PDF" aria-label="Add pages from another PDF" onclick={addPdf}><FilePlus2 size={17} /></button>
          <button class="btn bare icon" title={all ? 'Close PDF' : target.length > 1 ? `Delete ${target.length} pages` : 'Delete page'} aria-label={all ? 'Close PDF' : 'Delete page'} onclick={remove}><Trash2 size={17} /></button>
        </div>
      </div>{/if}
      <div class="desk" style:--bars="{bar + 26}px">
        <div class="tools lg glide fill" role="toolbar" aria-label="Editing tools" bind:offsetHeight={bar} {@attach lens}>
          {#each MODES as [m, name, Icon, key]}
            <button class={['btn bare icon', { here: ed.mode === m }]} aria-label={t(name)} title="{t(name)} ({key})" aria-pressed={ed.mode === m} onclick={() => ed.setMode(m)}><Icon size={18} /></button>
          {/each}
          <button class="btn bare icon" aria-label="Add image" title="Add image" onclick={pickImage}><ImagePlus size={18} /></button>
          <button class="btn bare icon" aria-label="Add signature" title="Add signature" onclick={signature}><Signature size={18} /></button>
          <div class="styles">
            {#if showText}
              <select aria-label="Font" value={ed.style.font} onchange={(e) => ed.restyle({ font: e.currentTarget.value })}>{#each app.about?.fonts ?? ['Arial'] as f}<option value={f} style="font-family:'{f}'">{f}</option>{/each}</select>
              <input class="input num size" type="number" min="4" max="300" step="1" aria-label="Text size" value={ed.style.size} onchange={(e) => ed.restyle({ size: Math.min(300, Math.max(4, Number(e.currentTarget.value) || 12)) })} />
              <button class="btn bare icon" aria-label="Bold" aria-pressed={ed.style.bold} onclick={() => ed.restyle({ bold: !ed.style.bold })}><Bold size={17} /></button>
              <button class="btn bare icon" aria-label="Italic" aria-pressed={ed.style.italic} onclick={() => ed.restyle({ italic: !ed.style.italic })}><Italic size={17} /></button>
              <input type="color" aria-label="Text colour" value={ed.style.color} onchange={(e) => ed.restyle({ color: e.currentTarget.value })} />
            {:else if showInk}
              <input type="color" aria-label="Line colour" bind:value={ed.ink} />
              <input class="thick" type="range" min="0.5" max="14" step="0.5" aria-label="Thickness" bind:value={ed.width} style="--at:{(ed.width / 14) * 100}%" />
              {#if ed.mode === 'rect' || ed.mode === 'ellipse'}<label class="fill"><input class="switch" type="checkbox" role="switch" bind:checked={ed.fill} />Fill</label>{/if}
            {:else if ed.mode === 'highlight'}
              <span class="inks glide ring">{#each ['#ffe45c', '#a8ec8c', '#9fdcff', '#ffb8d9'] as c}<button class={['swatch', { here: ed.marker === c }]} style="background:{c}" aria-label="Highlight colour" aria-pressed={ed.marker === c} onclick={() => (ed.marker = c)}></button>{/each}</span>
            {:else if ed.mode === 'select' && !ed.selection}
              <span class="soft clip">Drag to move. Double-click text to edit it.</span>
            {/if}
            {#if ed.selection}<button class="btn bare" onclick={() => ed.remove()}><Trash2 size={16} />Delete</button>{/if}
          </div>
        </div>
        <div class="view" bind:this={view} bind:clientWidth={room} onscroll={scrolled}>
          <div class="sheets">{#each doc.pages as p, i (p.id)}<Sheet {ed} index={i} {width} />{/each}</div>
        </div>
        {#if finding}
          <div class="find lg" role="search" {@attach lens}>
            <select aria-label="What to find" title="What to find" bind:value={kind} onchange={() => { if (typed) void tick().then(() => box?.focus()) }}>{#each KINDS as [k, name]}<option value={k}>{t(name)}</option>{/each}</select>
            {#if typed}<input class="input" type="text" placeholder={kind === 'custom' ? 'Pattern, such as INV-\\d+' : 'Find in this PDF'} aria-label={kind === 'custom' ? 'Regular expression' : 'Find in this PDF'} aria-invalid={!!unread} spellcheck="false" bind:this={box} bind:value={what}
              onkeydown={(e) => { if (e.key === 'Enter') look(e.shiftKey ? -1 : 1); else if (e.key === 'Escape') { e.stopPropagation(); endFind() } }} />{/if}
            <span class="num count" role="status">{unread ? t(unread) : looked ? (ed.hits.length ? `${ed.hit + 1} of ${ed.hits.length}${ed.hits.length === 1000 ? '+' : ''}` : 'Not found') : ''}</span>
            <button class="btn bare icon" title="Previous (Shift+Enter)" aria-label="Previous" disabled={!ed.hits.length} onclick={() => look(-1)}><ArrowUp size={16} /></button>
            <button class="btn bare icon" title="Next (Enter)" aria-label="Next" disabled={!ed.hits.length} onclick={() => look(1)}><ArrowDown size={16} /></button>
            <button class="btn bare" title="Put a redaction box over every match. Check them, and click any you want to keep, before you redact." disabled={!ed.hits.length} onclick={markFound}><EyeOff size={16} />Redact all</button>
            <button class="btn bare icon" title="Close (Esc)" aria-label="Close search" onclick={endFind}><X size={16} /></button>
          </div>
        {/if}
        <div class="zoom lg" {@attach lens}>
          {#if doc.pages.length > 1}<label class="num at">Page<input class="input num" inputmode="numeric" aria-label="Page number" value={ed.current + 1} style="width:{String(doc.pages.length).length + 2.6}ch"
            onfocus={(e) => e.currentTarget.select()} onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur() }}
            onchange={(e) => { const n = Math.round(Number(e.currentTarget.value)); if (n >= 1) go(Math.min(n, doc!.pages.length) - 1); e.currentTarget.value = String(ed.current + 1) }} /><span>of {doc.pages.length}</span></label>{/if}
          <button class="btn bare icon" aria-label="Zoom out" onclick={() => zoomBy(0.8)}><Minus size={16} /></button>
          <button class="btn bare num" title="Reset zoom (Ctrl+0)" onclick={() => (ed.zoom = 1)}>{Math.round(ed.zoom * 100)}%</button>
          <button class="btn bare icon" aria-label="Zoom in" onclick={() => zoomBy(1.25)}><Plus size={16} /></button>
        </div>
      </div>
    </div>
  </div>
{/if}

<Ask bind:this={askPassword} title="This PDF is password-protected" ok="Open">
  <input class="input" type="password" aria-label="Password" bind:value={password} />
  {#if wrong}<p class="bad">Wrong password. Try again.</p>{/if}
</Ask>
<Ask bind:this={askJoin} title="Join {many} PDFs?" ok="Join">
  <p>Their pages go into one PDF, in this order. You choose where to save it, and the originals are kept.</p>
  {#snippet extra(close)}<button type="button" class="btn" onclick={() => close('first')}>Open only the first</button>{/snippet}
</Ask>
<Ask bind:this={askLock} title={doc?.locked ? 'Change password' : 'Add password'} ok={doc?.locked ? 'Change password' : 'Add password'}>
  <p class="soft">Anyone opening this PDF will need it. Keep it somewhere safe, because a forgotten password can't be recovered.</p>
  <input class="input" type="password" autocomplete="new-password" placeholder="Password" aria-label="Password" bind:value={secret.first} />
  <input class="input" type="password" autocomplete="new-password" placeholder="Confirm password" aria-label="Confirm password" bind:value={secret.again} />
  {#if mismatch}<p class="bad">The passwords don’t match.</p>{/if}
  {#snippet extra(close)}{#if doc?.locked}<button type="button" class="btn" onclick={() => close('off')}>Remove password</button>{/if}{/snippet}
</Ask>
<Ask bind:this={askSigned} title="This PDF is signed" ok="Save a copy">
  <p>Saving changes breaks its digital signature, and that can’t be undone. Save a copy to keep the signed one as it is.</p>
  {#snippet extra(close)}<button type="button" class="btn" onclick={() => close('over')}>Save anyway</button>{/snippet}
</Ask>
<Ask bind:this={askLeave} title="Save your changes?" ok="Save">
  <p>{doc?.name} has changes that aren't saved yet.</p>
  {#snippet extra(close)}<button type="button" class="btn" onclick={() => close('discard')}>Don't save</button>{/snippet}
</Ask>
<Ask bind:this={askPending} title="Redact before saving?" ok="Redact and save">
  <p>You've marked areas that aren't redacted yet. Saved like this, the PDF would still contain what's under them.</p>
  {#snippet extra(close)}<button type="button" class="btn" onclick={() => close('plain')}>Save without redacting</button>{/snippet}
</Ask>
<Ask bind:this={askPrint} title="Print" ok="Print" easy>
  <label class="opt"><span>Pages</span><select bind:value={which}>
    <option value="all">All {doc?.pages.length} pages</option>
    <option value="current">Current page ({ed.current + 1})</option>
    {#if ed.picked.length > 1}<option value="picked">{ed.picked.length} selected pages</option>{/if}
    <option value="some">Page range</option>
  </select></label>
  {#if which === 'some'}
    <input class="input num" type="text" placeholder="1-5, 8" aria-label="Page range" aria-invalid={unclear} spellcheck="false" bind:value={range} oninput={() => (unclear = false)} />
    {#if unclear}<p class="bad">Enter page numbers from 1 to {doc?.pages.length}, such as 1-5, 8.</p>{/if}
  {/if}
</Ask>
<Ask bind:this={askMark} title="Add watermark" ok="Add to every page">
  <input class="input" aria-label="Watermark text" bind:value={mark.text} />
  <label class="opt"><span>Colour</span><input type="color" bind:value={mark.color} /></label>
  <label class="opt"><span>Opacity</span><input type="range" min="5" max="100" step="5" bind:value={mark.opacity} style="--at:{mark.opacity}%" /></label>
</Ask>
<Ask bind:this={askNumbers} title="Add page numbers" ok="Add to every page">
  <label class="opt"><span>Start at</span><input class="input num size" type="number" min="0" bind:value={numbers.start} /></label>
  <label class="opt"><span>Position</span><select bind:value={numbers.position}><option value="left">Bottom left</option><option value="center">Bottom centre</option><option value="right">Bottom right</option></select></label>
</Ask>
<Ask bind:this={askSign} title="Sign with your mouse, pen or finger" ok="Use this signature">
  <canvas bind:this={pad} width="1000" height="380" aria-label="Signature pad" onpointerdown={sign} onpointermove={sign} onpointerup={sign}></canvas>
  <p class="soft">Saved on this PC only, so you can use it again.</p>
  {#snippet extra(close)}
    <button type="button" class="btn bare" onclick={wipe}>Clear</button>
    {#if settings.signature}<button type="button" class="btn" onclick={() => close('saved')}>Use last signature</button>{/if}
  {/snippet}
</Ask>

<style>
  .editor { height: 100%; display: flex; flex-direction: column; }
  .bar { display: flex; align-items: center; gap: 0.35em; padding-block: 0; padding-inline: 1.3em 1em; background: var(--surface); container: bar / inline-size; }
  .top { flex: none; height: var(--top); padding-inline-end: var(--keys); border-bottom: 1px solid var(--line); }
  .desk { flex: 1; min-width: 0; position: relative; container-type: inline-size; }
  .tools, .zoom, .find { --in: 4px; position: absolute; z-index: 5; display: flex; align-items: center; padding: var(--in); border-radius: calc(var(--round) * 0.8 + var(--in)); }
  .tools { top: 12px; inset-inline-start: 14px; max-width: calc(100% - 40px); flex-wrap: wrap; gap: 2px; }
  .top { padding-inline-start: 0.7em; } .top h2 { flex: 1; } .top .btn:not(.icon) { margin-inline-start: 0.2em; }
  /* Next to the window's own buttons there's less room, so the words go first. */
  @container bar (max-width: 50em) { .top .btn > span { display: none; } .top .btn:has(> span) { padding: 0 0.7em; } }
  .top b { font: inherit; } @container bar (max-width: 36em) { .top b { display: none; } .top .btn.pour { padding: 0 0.7em; } }
  /* In the narrowest windows the name keeps the row beside the window's buttons, and everything else goes under it. */
  @container page (width < 36em) { .top { height: auto; flex-wrap: wrap; padding: 0 0.9em 0.6em; } .top h2 { flex: 1 0 100%; padding-inline-end: calc(var(--keys) / 1.3); line-height: calc(var(--top) / 1.3); } }
  .dot { display: inline-block; width: 0.45em; height: 0.45em; margin-inline-start: 0.4em; border-radius: 50%; background: var(--pour); vertical-align: middle; }
  .styles { display: flex; align-items: center; gap: 0.4em; margin-inline-start: 0.4em; padding-block: 0; padding-inline: 0.8em 0.5em; border-inline-start: 1px solid color-mix(in oklch, var(--ink) 22%, transparent); min-width: 0; min-height: 2.4em; } .styles:empty { display: none; }
  @container (max-width: 46em) { .styles { margin-inline-start: 0; padding-inline-start: 0.4em; border: 0; } }
  .size { width: 4.6em; } .thick { width: 9em; } .fill { display: flex; align-items: center; gap: 0.5em; margin-inline-start: 0.5em; }
  input[type='color'] { appearance: none; width: 2em; height: 2em; flex: none; padding: 0; border: 1px solid var(--edge); border-radius: 50%; background: none; overflow: hidden; }
  input[type='color']::-webkit-color-swatch-wrapper { padding: 0; } input[type='color']::-webkit-color-swatch { border: 0; }
  .swatch { width: 1.9em; height: 1.9em; border-radius: 50%; border: 1px solid #0003; padding: 0; } .inks { display: flex; gap: 0.5em; } .inks::before { border-radius: 50%; }
  .notice { display: flex; align-items: center; gap: 0.6em; padding-block: 0.6em; padding-inline: 1.3em 1em; background: var(--sunk); } .notice span { flex: 1; } .care { background: var(--warn-bg); box-shadow: inset calc(var(--way) * 3px) 0 0 var(--warn); }
  .work { flex: 1; min-height: 0; display: flex; position: relative; }
  .side { width: 9.5em; display: flex; flex-direction: column; border-inline-end: 1px solid var(--line); background: var(--surface); }
  .strip { flex: 1; min-height: 0; overflow: auto; padding: 0.9em 0.6em; display: flex; flex-direction: column; gap: 0.5em; }
  .thumb { display: grid; justify-items: center; gap: 0.3em; padding: 0.5em; border: 0; border-radius: var(--round); background: none; font-size: 0.9em; color: var(--soft); touch-action: none; }
  .thumb:hover { background: var(--sunk); } .thumb.picked { background: var(--sunk); color: var(--ink); }
  .thumb.on .num { font-weight: 700; color: var(--ink); }
  .mini { width: 6.2em; background: #fff; box-shadow: 0 0 0 1px #0002; } .strip:not(.hop)::before { transition: none; } .strip::before { transition-duration: 0.09s; border-radius: 1px; outline: 2.5px solid var(--pour-line); outline-offset: 0; }
  .mini img { width: 100%; height: 100%; display: block; } .mini img:not([src]) { visibility: hidden; }
  .carried { opacity: 0.35; } .gap { flex: none; height: 3px; border-radius: 3px; background: var(--pour); }
  .pageacts { display: flex; justify-content: center; gap: 0.2em; padding: 0.4em; border-top: 1px solid var(--line); }
  .view { height: 100%; scroll-padding-top: calc(var(--bars) - 10px); overflow: auto scroll; overflow-anchor: none; background: var(--sunk); }
  .sheets { display: flex; flex-direction: column; align-items: center; gap: 22px; padding: var(--bars) 28px 80px; width: max-content; min-width: 100%; }
  .find { inset-inline-start: 14px; bottom: calc(1.1em + var(--rise, 0px)); gap: 2px; max-width: calc(100% - 15em); } .find .input { width: 12em; min-width: 6em; flex-shrink: 1; border-color: transparent; background: color-mix(in oklch, var(--surface) 70%, transparent); } .find select { min-height: 2.1em; } .count { min-width: 5.4em; max-width: 19em; padding: 0 0.6em; text-wrap: balance; }
  @container (max-width: 46em) { .find { bottom: calc(4.2em + var(--rise, 0px)); max-width: calc(100% - 28px); } }
  .at { display: flex; align-items: center; gap: 0.45em; padding-block: 0; padding-inline: 0.7em 0.9em; margin-inline-end: 4px; border-inline-end: 1px solid var(--line); font-weight: 500; } .at .input { min-height: 1.9em; padding: 0 0.3em; text-align: center; }
  .zoom { inset-inline-end: 1.6em; bottom: calc(1.1em + var(--rise, 0px)); } .zoom .btn.num { min-width: 4.2em; padding: 0; }
  .opt { display: flex; align-items: center; justify-content: space-between; gap: 1.5em; font-weight: 500; } .opt input[type='range'] { max-width: 65%; }
  .bad { color: var(--bad); }
  canvas { width: 100%; background: #fff; border: 1px solid var(--line); border-radius: var(--round); touch-action: none; cursor: crosshair; }
</style>
