import type { World } from './worlds.ts'

export default {
  name: 'E-Ink', round: 2, layout: 'top', icons: 'ink',
  display: "'Literata Variable', Georgia, var(--cjk), serif", ui: "'Literata Variable', Georgia, var(--cjk), serif",
  vessel: { d: 'M10 7h20a4 4 0 0 1 4 4v31a4 4 0 0 1-4 4H10a4 4 0 0 1-4-4V11a4 4 0 0 1 4-4z', surface: 'step' },
} satisfies World
