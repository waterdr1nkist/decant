import type { World } from './worlds.ts'

export default {
  name: 'Northern Lights', round: 8, layout: 'dock', icons: 'frost',
  // 'Polar' is the Latin of Yu Gothic, which every Windows has. Polar.svelte says why it's only that.
  display: "'Polar', 'Segoe UI Variable Display', 'Segoe UI', var(--cjk), sans-serif", ui: "'Polar', 'Segoe UI Variable Text', 'Segoe UI', var(--cjk), sans-serif",
  // A jar cut from ice: no curves anywhere.
  vessel: { d: 'M14 3h12l3 2.500v4L27 12l6 5 1.500 4.500V41L29 46H11L5.500 41V21.500L7 17l6-5L11 9.500v-4z', surface: 'flat' },
  // A needle, a cut crystal, two of them, and two needles crossed.
  marks: {
    min: { f: 'M1 8.400 6.500 7 15 8.400 6.500 9.800z' }, max: { d: 'M5.200 2.400h5.600l2.800 2.800v5.600l-2.800 2.800H5.200l-2.800-2.800V5.200z' },
    back: { d: 'M6 4V3.400L7.400 2h5.200L14 3.400v5.200L12.600 10H12M3.600 5.600h5.200l1.400 1.400v5.400l-1.400 1.400H3.600l-1.400-1.400V7z' }, shut: { f: 'M1.800 1.800 9 7l5.200 7.200L7 9zM14.200 1.800 9 9l-7.200 5.200L7 7z' },
  },
} satisfies World
