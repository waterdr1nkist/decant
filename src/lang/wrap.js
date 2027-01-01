// Puts every word on a page through t(), when the app is built. Pages are written in plain English, so there's nothing to
// remember and nothing to forget: text between tags, and what's in the attributes below, is looked up in the language in use.
//
//   <button title="Open">Save {n} files</button>   becomes   <button title={t('Open')}>{t(`Save ${n} files`)}</button>
//
// An expression goes through t() if it can come out as words written there, like {playing ? 'Pause' : 'Play'}. One that's only a
// variable doesn't, because it could be somebody's file name: write t(name) where it's one of Decant's own words.
import MagicString from 'magic-string'
import { dirname, relative } from 'node:path'
import { parse } from 'svelte/compiler'

const SPOKEN = ['title', 'aria-label', 'placeholder', 'alt', 'label', 'ok', 'hint', 'button', 'text', 'of']
const SKIP = ['script', 'style', 'svg', 'code', 'kbd']
const word = (s) => /\p{L}{2}/u.test(s)
const wordy = (s) => word(s) && (/^[\p{Lu}(]/u.test(s.trim()) || / /.test(s.trim()))

/** The phrases an expression can come out as, with {} for anything filled in. */
export function phrases(e) {
  switch (e?.type) {
    case 'Literal': return typeof e.value === 'string' && wordy(e.value) ? [e.value] : []
    case 'TemplateLiteral': {
      const s = e.quasis.map((q) => q.value.cooked).join('{}')
      return [...(wordy(s.replaceAll('{}', '')) ? [s] : []), ...e.expressions.flatMap(phrases)]
    }
    case 'ConditionalExpression': return [...phrases(e.consequent), ...phrases(e.alternate)]
    case 'LogicalExpression': return [...phrases(e.left), ...phrases(e.right)]
    case 'TSAsExpression': case 'TSNonNullExpression': return phrases(e.expression)
    default: return []
  }
}

const quoted = (s) => s.replace(/[\\`]|\$\{/g, '\\$&')

/** Calls change(start, end, code, phrases) for each piece of text in a page. */
export function walk(source, change) {
  const code = (e) => source.slice(e.start, e.end)
  /** Text with expressions in it, as one sentence. */
  const sentence = (parts) => {
    const key = parts.map((p) => (p.type === 'Text' ? p.data : '{}')).join('').replace(/\s+/g, ' ').trim()
    const text = parts.map((p) => (p.type === 'Text' ? quoted(p.data.replace(/\s+/g, ' ')) : `\${${code(p.expression)}}`)).join('')
    return { text: `say_(\`${text}\`)`, keys: [key, ...parts.flatMap((p) => (p.type === 'Text' ? [] : phrases(p.expression)))] }
  }
  const visit = (n) => {
    if (!n || typeof n !== 'object') return
    if (Array.isArray(n)) return n.forEach(visit)
    if (SKIP.includes(n.name) && n.type === 'RegularElement') return
    if (n.type === 'Fragment') {
      for (let i = 0; i < n.nodes.length; i++) {
        const from = i
        while (['Text', 'ExpressionTag'].includes(n.nodes[i]?.type)) i++
        const run = n.nodes.slice(from, i)
        // Space at the ends belongs to the page, not to the sentence.
        while (run[0]?.type === 'Text' && !run[0].data.trim()) run.shift()
        while (run.at(-1)?.type === 'Text' && !run.at(-1).data.trim()) run.pop()
        if (!run.length) continue
        if (run.some((p) => p.type === 'Text' && word(p.data))) {
          const before = run[0].type === 'Text' ? run[0].raw.length - run[0].raw.trimStart().length : 0
          const after = run.at(-1).type === 'Text' ? run.at(-1).raw.length - run.at(-1).raw.trimEnd().length : 0
          const parts = run.map((p, k) => (p.type === 'Text' ? { ...p, data: k === 0 && k === run.length - 1 ? p.data.trim() : k === 0 ? p.data.trimStart() : k === run.length - 1 ? p.data.trimEnd() : p.data } : p))
          const { text, keys } = sentence(parts)
          change(run[0].start + before, run.at(-1).end - after, `{${text}}`, keys)
        } else for (const p of run) if (p.type === 'ExpressionTag') { const keys = phrases(p.expression); if (keys.length) change(p.start, p.end, `{say_(${code(p.expression)})}`, keys) }
      }
    }
    if (n.type === 'Attribute' && SPOKEN.includes(n.name) && n.value !== true) {
      const parts = [n.value].flat()
      if (parts.length === 1 && parts[0].type === 'ExpressionTag') {
        const keys = phrases(parts[0].expression)
        if (keys.length) change(n.start, n.end, `${n.name}={say_(${code(parts[0].expression)})}`, keys)
      } else if (parts.some((p) => p.type === 'Text' && word(p.data))) { const { text, keys } = sentence(parts); change(n.start, n.end, `${n.name}={${text}}`, keys) }
      return
    }
    for (const k in n) if (!['parent', 'metadata', 'css', 'instance', 'module'].includes(k)) visit(n[k])
  }
  const page = parse(source, { modern: true })
  visit(page.fragment)
  return page
}

export const translate = {
  name: 'decant-words',
  markup({ content, filename }) {
    if (!filename?.replaceAll('\\', '/').includes('/src/')) return
    const out = new MagicString(content)
    let any = false
    const page = walk(content, (start, end, text) => { any = true; out.update(start, end, text) })
    if (!any) return
    // Under a name no page uses, so a page's own t can't get in the way.
    const at = filename.replaceAll('\\', '/'), lang = `${at.slice(0, at.lastIndexOf('/src/'))}/src/lang/index.svelte`
    const line = `import { t as say_ } from '${relative(dirname(at), lang).replaceAll('\\', '/').replace(/^(?!\.)/, './')}';`
    if (page.instance) out.appendLeft(page.instance.content.start, line)
    else out.prepend(`<script lang="ts">${line}</script>`)
    return { code: out.toString(), map: out.generateMap({ hires: true, source: filename }) }
  },
}
