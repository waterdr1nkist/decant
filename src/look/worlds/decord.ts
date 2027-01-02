import type { World } from './worlds.ts'

export default {
  name: 'Decord',
  round: 8,
  layout: 'side',
  icons: 'cord',
  display: "'Segoe UI Variable Display', 'Segoe UI', var(--cjk), sans-serif",
  ui: "'Segoe UI Variable Text', 'Segoe UI', var(--cjk), sans-serif",
  vessel: {
    d: 'M14 3h12a2 2 0 0 1 2 2v3a1.5 1.5 0 0 1-1.5 1.5V12c0 3 7.5 4 7.5 10v16a7 7 0 0 1-7 7H13a7 7 0 0 1-7-7V22c0-6 7.5-7 7.5-10V9.5A1.5 1.5 0 0 1 12 8V5a2 2 0 0 1 2-2z',
    surface: 'flat',
  },
  // Crisp flat Windows/Discord-style window controls.
  marks: {
    min: { d: 'M3 8.5h10' },
    max: { d: 'M3.5 3.5h9v9h-9z' },
    back: { d: 'M3.5 5.5h7v7h-7zM5.5 5.5V3.5h7v7h-2' },
    shut: { d: 'M3.5 3.5l9 9M12.5 3.5l-9 9' },
  },
} satisfies World
