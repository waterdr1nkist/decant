import type { World } from './worlds.ts'

export default {
  name: 'Star Atlas', round: 2, layout: 'side', icons: 'chart',
  display: "'Sitka Banner', 'Palatino Linotype', var(--cjk), serif", ui: "'Sitka Text', 'Sitka Small', Georgia, var(--cjk), serif",
  // A celestial globe on its foot.
  vessel: { d: 'M14.500 3h11a2 2 0 0 1 0 4H24.200V9.560A16 16 0 0 1 24.500 40.350C25 42.300 27.200 42.600 29 44.200a1.050 1.050 0 0 1-.7 1.800H11.700a1.050 1.050 0 0 1-.7-1.800C12.800 42.600 15 42.300 15.500 40.350A16 16 0 0 1 15.800 9.560V7H14.500a2 2 0 0 1 0-4z', surface: 'wave' },
  // A moon lying low, the sun, a half moon, and a star turned into a cross.
  marks: {
    min: { f: 'M2.300 7A6 6 0 0 0 13.700 7A7.600 7.600 0 0 1 2.300 7z' },
    max: { d: 'M8 2.600a5.400 5.400 0 1 0 0 10.800a5.400 5.400 0 1 0 0-10.800z', f: 'M8 6.500a1.500 1.500 0 1 0 0 3a1.500 1.500 0 1 0 0-3z' },
    back: { d: 'M8 2.600a5.400 5.400 0 1 0 0 10.800a5.400 5.400 0 1 0 0-10.800z', f: 'M8 2.600a5.400 5.400 0 0 1 0 10.800z' },
    shut: { f: 'M2.600 2.600L8 6.500L13.400 2.600L9.500 8L13.400 13.400L8 9.500L2.600 13.400L6.500 8z' },
  },
} satisfies World
