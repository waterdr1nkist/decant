import type { World } from './worlds.ts'

export default {
  name: 'Northern Lights', round: 12, layout: 'dock', icons: 'frost',
  display: "'Segoe UI Variable Display', 'Segoe UI', var(--cjk), sans-serif", ui: "'Segoe UI Variable Text', 'Segoe UI', var(--cjk), sans-serif",
  vessel: { d: 'M13 3h14a2 2 0 0 1 2 2v3.500c0 1-.6 1.600-1.200 2.200C30 13 34 15 34 21v20a5 5 0 0 1-5 5H11a5 5 0 0 1-5-5V21c0-6 4-8 6.200-10.300C11.600 10.100 11 9.500 11 8.500V5a2 2 0 0 1 2-2z', surface: 'wave' },
} satisfies World
