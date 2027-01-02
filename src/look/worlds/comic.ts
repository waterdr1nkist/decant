import type { World } from './worlds.ts'
// A page of a printed comic. See comic.css.
export default {
  name: 'Comic', round: 4, layout: 'side', icons: 'print',
  display: "'Segoe UI Black', 'Segoe UI', var(--cjk), sans-serif", ui: "'Trebuchet MS', 'Segoe UI', var(--cjk), sans-serif",
  // A flask, as on the desk of every inventor in every comic.
  vessel: { d: 'M14 3h12a2 2 0 0 1 2 2.200l-.700 10.300 9.200 21.200c2 4.700-.700 9.300-5.500 9.300H9c-4.800 0-7.500-4.600-5.500-9.300l9.200-21.200L12 5.200A2 2 0 0 1 14 3z', surface: 'wave' },
} satisfies World
