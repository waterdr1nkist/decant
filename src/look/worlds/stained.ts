import type { World } from './worlds.ts'

export default {
  name: 'Stained Glass', round: 2, layout: 'side', icons: 'lead',
  display: "'Palatino Linotype', 'Book Antiqua', var(--cjk), serif", ui: "'Palatino Linotype', 'Book Antiqua', var(--cjk), serif",
  // A lancet window, filling with light.
  vessel: { d: 'M20 1.800C22.200 6.600 33.800 11.400 34.400 23V43.500C34.400 44.900 33.300 46 31.900 46H8.100C6.700 46 5.600 44.900 5.600 43.500V23C6.200 11.400 17.800 6.600 20 1.800z', surface: 'flat' },
} satisfies World
