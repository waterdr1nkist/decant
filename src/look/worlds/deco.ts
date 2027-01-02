import type { World } from './worlds.ts'

/** The lobby of a 1930s tower. The tools are the floors of its lift, and the needle of the brass dial over them shows which one you're on. */
export default {
  name: 'Art Deco', round: 7, layout: 'top', icons: 'deco',
  display: "Corbel, 'Segoe UI', var(--cjk), sans-serif", ui: "Corbel, 'Segoe UI', var(--cjk), sans-serif",
  /** A decanter of cut crystal: a narrow neck, shoulders cut straight down to a wide belly, and a flat foot. Its facets are in deco.css. */
  vessel: { d: 'M15 2h10l-1.400 3.200v5.600L33.500 19l2.700 5.500V38L31.800 46H8.200L3.800 38V24.500L6.500 19l9.900-8.200V5.200z', surface: 'wave' },
  /** A line, a pane with its corners cut, two of them, and a cross that meets in a jewel. */
  marks: {
    min: { d: 'M3 9.500h10' },
    max: { d: 'M5 3h6l2 2v6l-2 2H5l-2-2V5z' },
    back: { d: 'M3.500 6h5L10 7.500v5L8.500 14h-5L2 12.500v-5zM6 3.500L7.500 2h5L14 3.500v5L12.500 10' },
    shut: { d: 'M3.300 3.300L6.400 6.400M9.600 9.600l3.100 3.100M12.700 3.300L9.600 6.400M6.400 9.600l-3.100 3.100', f: 'M8 6.100L9.900 8 8 9.900 6.100 8z' },
  },
} satisfies World
