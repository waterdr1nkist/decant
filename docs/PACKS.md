# Style packs

A style pack changes what Decant looks and sounds like. It's a zip with a few small files in it, named `something.decant-look`. Nothing in one is ever run: colours are read
into colours, the jar into one outline, and sounds into numbers. Whatever can't be read that way turns the whole pack down, and Decant says which file and which part.

Put one on in **Settings → Appearance → Style → Import .decant-look file…**, or in **Settings → Add-ons → Styles**. Removing the one that's on goes back to Glass.

Eleven come with Decant: [Sakura](../src-tauri/looks/sakura), [Ocean](../src-tauri/looks/ocean), [Parchment](../src-tauri/looks/parchment), [Stained Glass](../src-tauri/looks/stained),
[Star Atlas](../src-tauri/looks/atlas), [Comic](../src-tauri/looks/comic), [Metro](../src-tauri/looks/metro), [Art Deco](../src-tauri/looks/deco), [Campfire](../src-tauri/looks/campfire),
[Northern Lights](../src-tauri/looks/polar) and [E-Ink](../src-tauri/looks/e-ink). Their colours and sounds are in packs like any other, which go through the same checks and are CC0: copy whatever you like.
Their layout, scenery, icons and movement are code, so those are part of Decant itself, as a **world** that a pack can be based on. Yours can be too: see `base` below.

## What's in one

| File | At most | |
|---|---|---|
| `manifest.json` | 8 KB | Has to be there |
| `look.css` | 16 KB | Colours and two curves |
| `vessel.svg` | 16 KB | The jar that fills while something is being done |
| `voice.json` | 32 KB | Sounds |
| `font.woff2` | 2 MB | Letters, under the SIL Open Font License |
| `font-license.txt` | 32 KB | That licence, if there's a font |

The files go at the top of the zip, not in a folder, and nothing else may be in it. The whole pack can be up to 3 MB. Everything but the manifest can be left out, and then that
part is the same as in the look the pack is based on.

With PowerShell, in the folder the files are in:

```powershell
Compress-Archive -Path manifest.json, look.css -DestinationPath mine.zip; Rename-Item mine.zip mine.decant-look
```

## manifest.json

```json
{ "format": 1, "id": "night-shift", "name": "Night Shift", "about": "Amber on brown", "author": "You", "license": "CC0-1.0", "base": "plain", "round": 6, "icons": "lucide", "letters": "sans", "page": "dots", "surface": "flat", "pour": "#e8a33d" }
```

| | |
|---|---|
| `format` | `1`, or `2` if it's based on a world. Decant 0.9 and later read both |
| `id` | 2 to 32 small letters, digits and dashes. A pack with the same id takes the place of the one before, and Decant's own ids are taken |
| `name` | Up to 30 characters |
| `about`, `author`, `license` | Up to 80, 60 and 40 characters. Can be left out, and so can everything below |
| `base` | The look it changes: `glass`, `plain`, `paper`, `deck`, `clay`, `pixel` or `glow`. Buttons, switches and the sidebar are built like that look's. With format 2 it can also be a world: `sakura`, `ocean`, `parchment`, `stained`, `atlas`, `comic`, `metro`, `deco`, `campfire`, `polar` or `eink`. Then the layout, scenery, logo and movement come with it, in your colours |
| `round` | Corners, 0 to 18 pixels |
| `icons` | `lucide`, `plain`, `pixel`, `paper`, `deck` or `clay`. With format 2 also those the worlds have: `brush`, `pen`, `chart`, `glass`, `lead`, `print`, `line`, `deco`, `carved`, `frost` or `ink` |
| `letters` | `narrow`, `mono`, `serif` or `sans`, which every copy of Windows has |
| `page` | What's behind everything: `grid`, `dots`, `scan` or `plain` |
| `surface` | The liquid's surface: `wave`, `flat` or `step` |
| `pour` | The liquid's colour, as `#rrggbb`, unless somebody has picked an accent colour |
| `font` | What the pack's own letters are for: `titles` or `all` |

Anything else in it turns the pack down.

## look.css

Only `:root { }`, or one of its modes, and only these:

```css
:root { --spring: cubic-bezier(0.3, 1.3, 0.5, 1); }
:root[data-tone='dark'] { --bg: #1d1610; --sunk: #15100b; --surface: #271e16; --line: #43352a; --edge: #9a7f68; --ink: #fbf3ea; --soft: #d3bfac; }
```

- **Modes**: `light`, `slate` (Ash), `dark` and `oled` (Onyx). A mode you leave out has the colours of the theme somebody chose.
- **The page**: `--bg` behind everything, `--sunk` for what's pressed in, `--surface` for panels, `--line` between things, `--edge` around buttons, `--ink` for words, `--soft` for
  quieter words, `--focus` for the keyboard's ring.
- **The sidebar**: `--nav`, `--nav-light`, `--nav-hover`, `--nav-held`, `--nav-line`, `--nav-ink`, `--nav-soft`.
- **Motion**: `--spring` for what moves and `--settle` for what stops, as a `cubic-bezier()` or `steps()` with up to 20 steps. `steps(n, end)` waits before its first step, so it
  feels slow. Use `start`.
- Colours are `#rgb`, `#rrggbb` or `oklch(l c h)`, without transparency.

There's no `url()`, `var()`, `@import`, `@font-face` or any other rule, selector or property.

**It has to be readable.** When a pack is opened, its colours are put together with every theme in every mode and measured as WCAG does: 4.5:1 for words and 3:1 for edges. If one
isn't enough, the pack isn't used, and Decant says which mode it was and what.

## vessel.svg

One closed `<path>` in a picture of 40 × 48, and nothing around it:

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 48"><path d="M8 4h24v4l-3 4v32H11V12L8 8z"/></svg>
```

Up to 4,000 characters, ending in `z`. The liquid fills the inside from the bottom, so leave room there.

## voice.json

A list of notes for each sound: `press`, `release`, `type`, `select`, `on`, `off`, `add`, `delete`, `undo`, `done`, `error`, `start`, `stop` and `clip`. One that's left out is the
base's own, and an empty list is silence.

```json
{ "press": [["sine", 392, 0.8, 46], ["noise", 784, 0.2, 12, { "q": 0.9, "lp": 2000 }]], "type": [] }
```

A note is its wave (`sine`, `triangle`, `p25`, `p50` or `noise`), its pitch (40 to 8000 Hz), how loud it is next to the others in the same sound (up to 2), and how many
milliseconds it takes to die away (1 to 1200). Up to 16 notes make a sound. A fifth part can shape it:

| | | |
|---|---|---|
| `at` | 0–1000 | Starts this many ms later |
| `a`, `h` | 0.5–300, 0–400 | Ms to reach full loudness, and to stay there |
| `to`, `gl` | 40–8000, 1–600 | Glides to this pitch, over this many ms |
| `q`, `lp` | 0.1–20, 200–8000 | How narrow a band of noise is, and where it's cut off |
| `grain` | 100–10,000 | Noise made of this many taps a second |
| `steps` | true or false | Falls in steps, as old game chips did |

Loudness is measured and set by Decant, so no pack is louder than another. What makes sounds easy to live with: `on`, `start`, `add`, `undo` and `done` rise, `off`, `stop` and
`delete` fall, and `error` is two low notes. Most of it between 250 and 1,650 Hz, little between 2 and 5 kHz, where it hurts, and little below 200 Hz, which laptops barely play.
Clicks are over within 70 ms. `node --test tests/sounds.test.ts` measures all of that for Decant's own.

## How it's kept safe

- The zip is opened in memory. A name that leads out of it, a link, a file that isn't in the table above, two files with one name, or more in a file than it says, turns it down. Nothing is unpacked: the pack is
  kept as the one file it came in.
- The engine turns down text with `<script`, `javascript:`, `url(`, `@import` and the like in it ([`looks.rs`](../src-tauri/src/looks.rs)), and then the page reads what's left
  strictly ([`pack.ts`](../src/look/pack.ts)). Only the numbers, colours and outline that come out of that are used, never the file's own text.
- A pack can't reach the internet, other files or your settings.
