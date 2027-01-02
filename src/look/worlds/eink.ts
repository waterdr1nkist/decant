import type { World } from './worlds.ts'

export default {
  name: 'E-Ink', round: 3, layout: 'top', icons: 'ink',
  display: "'Literata Variable', Georgia, var(--cjk), serif", ui: "'Literata Variable', Georgia, var(--cjk), serif",
  vessel: { d: 'M14 2.500h12a1.500 1.500 0 0 1 1.500 1.500v3.500a1.500 1.500 0 0 1-1.500 1.500v2.500c0 3.500 8 4.500 8 11v19a4 4 0 0 1-4 4H10a4 4 0 0 1-4-4v-19c0-6.500 8-7.500 8-11V9a1.500 1.500 0 0 1-1.500-1.500V4A1.500 1.500 0 0 1 14 2.500z', surface: 'flat' },
  // Solid and square, as if set with the type.
  marks: {
    min: { f: 'M3 7h10v2.200H3z' }, max: { f: 'M3 3h10v10H3zM4.500 6v5.500h7V6z' },
    back: { f: 'M5.500 2.500h8v8h-2.300V9h.900V5H7v.400H5.500zM2.500 6.300h7.200v7.200H2.500zM3.900 8.700v3.400h4.400V8.700z' },
    shut: { f: 'M4.400 2.900L8 6.500l3.600-3.600 1.500 1.500L9.500 8l3.600 3.600-1.500 1.500L8 9.500l-3.600 3.600-1.500-1.500L6.500 8 2.900 4.400z' },
  },
} satisfies World
