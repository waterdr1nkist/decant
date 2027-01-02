import type { World } from './worlds.ts'

export default {
  name: 'Metro', round: 5, layout: 'side', icons: 'line',
  // Bahnschrift is drawn after the DIN letters that are on real signs, and comes in two widths.
  display: "Bahnschrift, 'Segoe UI', var(--cjk), sans-serif", ui: "Bahnschrift, 'Segoe UI', var(--cjk), sans-serif",
  // A train coming towards you: a narrow roof, straight sides, and 45-degree corners below.
  vessel: { d: 'M13 3.5h14c.9 0 1.7.4 2.2 1l4.9 5.4c.6.6.9 1.4.9 2.2v26.2c0 .8-.3 1.5-.9 2.1l-3.3 3.2c-.5.6-1.3.9-2.1.9H11.3c-.8 0-1.6-.3-2.1-.9L5.9 40.4C5.3 39.8 5 39.1 5 38.3V12.1c0-.8.3-1.6.9-2.2L10.8 4.5c.5-.6 1.3-1 2.2-1z', surface: 'flat' },
  // Pictograms from the same hand as the rest.
  marks: {
    min: { f: 'M2.8 6.9h10.4v2.2H2.8z' },
    max: { f: 'M2.8 2.8h10.4v10.4H2.8zM5 5v6h6V5z' },
    back: { f: 'M5.3 1.9h8.8v8.8h-2.2V4.1H5.3zM1.9 5.4h8.7v8.7H1.9zM4.1 7.6v4.3h4.3V7.6z' },
    shut: { f: 'M4.1 2.5L8 6.4l3.9-3.9 1.6 1.6L9.6 8l3.9 3.9-1.6 1.6L8 9.6l-3.9 3.9-1.6-1.6L6.4 8 2.5 4.1z' },
  },
} satisfies World
