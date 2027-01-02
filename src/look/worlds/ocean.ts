import type { World } from './worlds.ts'

export default {
  name: 'Ocean', round: 16, layout: 'dock', icons: 'glass',
  display: "Candara, 'Segoe UI', var(--cjk), sans-serif", ui: "Candara, 'Segoe UI', var(--cjk), sans-serif",
  // A float from a fishing net: round, with a short neck.
  vessel: { d: 'M15.500 3.500h9c1.200 0 2 .8 1.900 2l-.5 5.100c0 1.200.6 2 1.700 2.600 5.600 2.800 9 8 9 14.800C36.600 38 29.300 46 20 46S3.400 38 3.400 28c0-6.800 3.400-12 9-14.800 1.100-.6 1.700-1.400 1.700-2.600l-.5-5.100c-.1-1.200.7-2 1.900-2z', surface: 'wave' },
} satisfies World
