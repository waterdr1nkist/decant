// The tools, and the order they're in down the side. Nothing here draws, so tests/order.test.ts can try it.

export type Tool = 'convert' | 'download' | 'compress' | 'video' | 'sound' | 'photo' | 'pdf' | 'record' | 'clips' | 'clean' | 'rename' | 'history'
/** These have an area of their own at the top of the sidebar. The rest are for files. */
export const CAPTURE: Tool[] = ['clips', 'record']
/** The file tools by what they do to a file. What people come for most is first. */
const GROUPS: [string, Tool[]][] = [['Process', ['convert', 'download', 'compress', 'clean']], ['Edit', ['video', 'sound', 'photo', 'pdf']], ['Organise', ['rename', 'history']]]
export const TOOLS: Tool[] = [...GROUPS.flatMap(([, tools]) => tools), ...CAPTURE]
/** How they came before they had groups, until settings reached rev 3. */
const BEFORE: Tool[] = ['convert', 'download', 'compress', 'video', 'sound', 'photo', 'pdf', 'clean', 'rename', 'history']

/** A saved order, with the tools added since at the end. Somebody who never changed it gets today's order, and anybody who did keeps theirs. */
export function ordered(saved: unknown[], rev: number): Tool[] {
  const kept = [...new Set(saved)].filter((t) => TOOLS.includes(t as Tool)) as Tool[]
  const files = kept.filter((t) => !CAPTURE.includes(t))
  const follows = (order: Tool[]) => files.every((t, i) => i === 0 || order.indexOf(t) > order.indexOf(files[i - 1]))
  return follows(TOOLS) || (rev < 3 && follows(BEFORE)) ? [...TOOLS] : [...kept, ...TOOLS.filter((t) => !kept.includes(t))]
}

/** File tools under their headings. In an order of somebody's own that splits a group up, they're one list without any. */
export function grouped(files: Tool[]): { name: string; tools: Tool[] }[] {
  const runs: { name: string; tools: Tool[] }[] = []
  for (const t of files) {
    const name = GROUPS.find(([, tools]) => tools.includes(t))![0]
    if (runs.at(-1)?.name === name) runs.at(-1)!.tools.push(t)
    else runs.push({ name, tools: [t] })
  }
  return runs.length > 1 && new Set(runs.map((r) => r.name)).size === runs.length ? runs : [{ name: '', tools: files }]
}

/** Places to start from in the first setup: what each one shows. Everything else can be switched back on. */
export const PROFILES: [name: string, shows: Tool[]][] = [
  ['Gamer and clips', ['clips', 'record', 'download', 'compress', 'video', 'sound', 'history']],
  ['File toolkit', ['convert', 'download', 'compress', 'clean', 'video', 'sound', 'photo', 'pdf', 'rename', 'history']],
  ['All tools', TOOLS],
]
