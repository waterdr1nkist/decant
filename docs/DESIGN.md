# Decant's design

**The idea.** To decant is to pour something from one vessel into another. That's what the app
does to files, so files are shown as small glass jars, and a jar fills up as its job runs. The fill
level is the real progress. Everything else stays quiet so the jars are what you notice.

## What people come to do

| Tool | The one thing it has to make easy |
|---|---|
| Convert | Drop files, pick what they should become, go |
| Download | Paste a link, pick video or sound, go |
| Compress | Say how small, or press a preset, and see how much was saved |
| Edit video | Drag two handles, keep that part |
| PDF | Click something on the page and change it |

Every tool has the same shape: a title, the work in the middle, and one main button at the bottom
right next to where files will be saved. The PDF editor swaps the bottom bar for a toolbar.

## Colour

Colours come from two choices, so any combination holds together.

- **Glass** is a hue that tints the sidebar and, very faintly, every grey in the app.
- **Pour** is the accent. It fills jars, the main button and the selected tool, and nothing else.

| Preset | Glass | Pour |
|---|---|---|
| Bottle (default) | deep bottle green | amber |
| Cobalt | apothecary blue | coral |
| Claret | wine | peach |
| Tonic | brown medicine glass | sea green |
| Smoke | neutral grey | blue |

Greys are defined in OKLCH, which keeps contrast the same when the hue changes. Text on the pour
colour switches between dark and light by measured contrast. The pour is never used for body text.

## Type

Familjen Grotesk for titles and the wordmark. Segoe UI Variable, the Windows 11 system font, for
everything else, so the app feels native and stays sharp at small sizes. Sizes, percentages and
times use tabular figures so they don't jiggle while they count.

## What can be customised

Light, dark or matching Windows. Glass and pour, including any custom pour colour. Corner
roundness, spacing, text size, motion, a slim or full sidebar, the order of the tools and which ones
show, the tool Decant opens with, where each tool saves, and how many jobs run at once.

## Rules

- Files are checked the moment they're added, and a problem is shown on that file's own row with
  what to do about it.
- Dragging always has a button that does the same thing.
- Originals are never changed or overwritten. Only the PDF editor's Save replaces a file.
- Buttons say what will happen: "Convert 4 files", not "Start".
- Anything that acts by itself is off until it's switched on, says what it did in the same list as
  everything else, and never touches the files it was given. The exceptions are the right-click menu
  and looking for new versions, which are on and can be switched off.
- Everything works from the keyboard, with a visible focus ring.
- Motion only shows progress or a change of state, and it stops when Windows asks for less motion.

## References

- [Windows 11 design principles](https://learn.microsoft.com/windows/apps/design/design-principles):
  calm, familiar, and quiet long-lived surfaces.
- [Windows title bar guidance](https://learn.microsoft.com/windows/apps/design/basics/titlebar-design)
- [Siemens iX upload guide](https://ix.siemens.io/docs/components/upload/guide): show each file's
  state on the file, and keep pop-up messages for things that aren't about one file.
- [Uploadcare on file uploader UX](https://uploadcare.com/blog/file-uploader-ux-best-practices/) and
  [Filestack on upload states](https://blog.filestack.com/upload-file-ui-design-components-states-and-errors/):
  check files on drop, always offer a browse button, write errors people can act on.
- [Dabbit](https://dabbit.app/), [Pip](https://pipdot.app/) and [Congrue](https://www.congrue.ai/), for
  how far one accent, solid colour and confident type can carry a small app.
