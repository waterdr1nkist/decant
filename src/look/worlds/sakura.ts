import type { World } from './worlds.ts'

export default {
  name: 'Sakura', round: 6, layout: 'top', icons: 'brush',
  display: "Gabriola, 'Yu Mincho', var(--cjk), serif", ui: "Corbel, 'Segoe UI', var(--cjk), sans-serif",
  vessel: { d: 'M15.500 3h9c1.300 0 2 .8 1.700 2-.4 1.700-1.700 2.800-1.700 4.600 0 4.600 9.900 8 9.900 19.900C34.400 39.500 29.500 46 20 46S5.600 39.500 5.600 29.500C5.600 17.600 15.500 14.200 15.500 9.600c0-1.800-1.300-2.900-1.700-4.600-.3-1.200.4-2 1.700-2z', surface: 'wave' },
} satisfies World
