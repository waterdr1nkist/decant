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
| Edit audio | Drag two handles on the wave, keep that part |
| Edit photos | See the photo as it will be saved, and do the same to all of them |
| Edit PDF | Click something on the page and change it |
| Record | Choose what to record on a picture of the screen, press one button |
| Record, Clips | Save what just happened with one key, without leaving the game |
| Remove metadata | See what a file says about you before you share it |
| Rename files | See every new name before anything changes |
| History | Find the thing you made yesterday |

Every tool has the same shape: a title, the work in the middle, and one main button at the bottom
right next to where files will be saved. The PDF editor swaps the bottom bar for a floating toolbar.

## Colour

Colours come from two choices, so any combination holds together.

- **Glass** is a hue that tints the sidebar and, very faintly, every grey in the app.
- **Pour** is the accent. It fills jars, the main button, switches and whatever is selected, and nothing else.

A theme is a glass and a pour that suit each other. The pour comes from the far side of the colour wheel,
so it always stands out. Each glass has a second hue for the light coming through its corners.

| Theme | Glass | Pour |
|---|---|---|
| Clear (default) | almost no colour | blue |
| Original | navy | amber |
| Smoke | cool grey-blue | pale blue, deeper in Light |
| Porcelain | warm grey | terracotta |
| Bottle | bottle green, lit yellow-green | amber |
| Sea glass | worn green-blue | sand |
| Cobalt | apothecary blue | apricot |
| Amethyst | violet, lit blue | lime |
| Damson | plum | mint |
| Claret | wine | champagne |
| Copper | burnt orange | sky blue |
| Tonic | brown medicine glass | sea green |
| Olive | olive oil bottle | lavender, deeper in Light |
| Aurora, Sunset, Tide, Orchid | one colour running into another | mint, orange, yellow, pink |
| Noir (Onyx only) | black, no colour | white |
| Neon (Onyx only) | black with a cyan edge | hot pink |

Four quiet themes come first, because that's what most people keep. Clear is the one Decant starts with: with almost no colour of its own,
it lets photos, videos and the one blue button stand out. Only hue and strength are chosen by hand, in `src/look/themes.ts`.
`src/look/palette.ts` works out how light each colour has to be, so text and edges can always be seen, and moves a custom accent only as
far as its label needs. `node --test tests/colour.test.ts` checks the sums.

Two greys draw lines. `--edge` goes round anything that can be pressed or typed in and is at least 3:1, and `--line` only divides things up.
**Contrast** in Settings makes text and edges stronger. Auto follows Windows, and High also makes the bars solid.

Any theme works in any mode, except the two made for OLED screens. Those only apply in Onyx, and the theme
you had before comes back when you leave it.

| Mode | What it is |
|---|---|
| Light | Near-white, faintly tinted by the theme |
| Ash | A real grey between light and dark. The theme only leans on it |
| Dark | Near-black, faintly tinted by the theme |
| Onyx | A black window with the pixels off. Shadows can't show on black, so edges are drawn with light |

There's no title bar, so the page reaches every edge of the window. The hairline round it follows the theme on
Windows 11, and so does the D in the sidebar and on the taskbar. Explorer only looks at an installed app's icon again when it's next opened,
so Decant's window goes by a name of its own there and can change at once. If Decant is pinned, it takes the pinned name, so that the two
stay one button, and the icon follows the next time it's opened.

### The logo

The mark is a D that's also a glass, half full. Its outline is as thick and as bright as the letters after it, and the liquid stays inside.
Without the outline, the empty half faded into the sidebar and the name read as "ecant". The D has to be a letter first and a glass second.
`scripts/app-icon.mjs` writes the logo's files from the drawing the app uses, in the colours of Clear.

Greys are defined in OKLCH, which keeps contrast the same when the hue changes. Text on the pour
colour switches between dark and light by measured contrast. The pour is never used for body text.

## The top of the window

- The page's own title row is the title bar. Minimise, maximise and close sit at its right end, so nothing is
  added above the page. `--top` is the row's height and `--keys` is the room those buttons take.
- The three buttons are small glass wells with liquid in them, not the system's icons. Minimise is a wave settling,
  maximise is an open jar, restore is one jar pouring into another, and close is two curved strokes that cross. The liquid rises
  on hover, red for Close. Their size, order and place stay the Windows ones, so nobody has to look for them.
- Any empty part of that row, or of the sidebar, moves the window. Double-clicking it maximises.
- Each button reaches the very top of the window, and Close reaches the corner, so they're easy to hit.
- The page can't offer Windows 11's snap layouts by itself. A small see-through native window sits over the
  maximise button and answers for it. See `src-tauri/src/frame.rs`.
- An open dialog blocks the page, but never moving, minimising or closing the window.
- Decant opens where it was last left, unless that screen has gone.

## Liquid Glass

Bars that float over the work are made of Decant's own coloured glass, so the page shows through and
bends at their edges. The work itself is never glass. That keeps the jars, files and pages the
clearest things in the window.

| Surface | Material |
|---|---|
| PDF tools, zoom, the bottom bar | `.lg` with the `lens` attachment: see-through, blurred, bent at the edge |
| Menus, dropdowns, dialogs, messages | `.lg-thick`: nearly solid and frosted, never bent, because they're for reading |
| Sidebar | A solid vessel of coloured glass. Nothing scrolls behind it, so there's nothing to blur |
| Main button | A sheen (`--gloss`) and a lit top edge (`--shine`), above a visible side (`--pour-side`) |
| Selected tool, chosen preset, switches | Pressed in and filled with the pour (`--latched`) |
| Slider knobs | Turn to glass only while they're held |
| File rows, drop zones, jars, settings, PDF pages | Solid |

How it works, in `src/app.css` and `src/lib/glass.ts`:

- The bend is real refraction. Snell's law on a rounded bevel gives a displacement map the exact size
  of the bar, which `backdrop-filter: url(#...)` applies. It's redrawn only when the bar changes size,
  and it's plain blur while that happens.
- Never put glass on glass. Buttons on a bar have no material of their own.
- Text on a bar uses `--ink`, not `--soft`, because anything could be behind it. The fills are the
  lowest that look right while keeping 4.5:1 over black, white and vivid colours in every
  theme. Don't go under 54% in light mode or 69% in dark mode.
- The sheen moves away from the text colour, so it can only add contrast, even on a custom pour.
- Small labels on the sidebar are measured on the real pixels behind them, in every style, mode and theme. None may be below 4.5:1.
- Styles without glass (Paper, Deck and Pixel) don't blur or bend what's behind a bar, so they cost the graphics card nothing.
- Corners are concentric. A bar's radius is the radius of the button in it plus the gap between them,
  so everything still follows the Corners setting.
- Turning off Glass effects, turning off transparency in Windows, or using a contrast theme sets
  `data-solid`, which makes the same shapes solid.
- The window itself stays opaque. Mica only takes a tint from the wallpaper, Acrylic isn't meant for
  large backgrounds, and page glass can't bend what's behind the window.

## Motion

- One highlight per group glides to whatever is selected: tools in the sidebar, PDF tools, presets,
  colours, pages and clips. Put `glide` on the group and `here` on the selected thing. The browser's
  anchor positioning does the rest, so there's no measuring in JavaScript.
- The sidebar highlight's leading edge sets off first, so it stretches like a drop of liquid.
- A page slides in from the direction the highlight travelled. The bottom bar stays put.
- The curves are real damped springs. `--spring` bounces about 11% and is for short hops. `--settle`
  bounces 2% and is for longer trips, where a big bounce would leave its track.
- Switching takes about a fifth of a second, and most of the distance is covered in the first tenth.
  People do it all day, so it should feel instant with a bit of life, never like waiting.
- Long trips aren't travelled. To and from Settings, the highlight drops in from just beside its new place.
  In a PDF, going one page up or down glides. Going further just appears, with no motion.
- Everything can be interrupted, and nothing waits for an animation to finish.
- The Animation setting, or asking Windows for less motion, makes every change instant.

### Things that behave like what they are

These are what make the app feel fluid. Each one is about liquid, glass or keys, and says something.

- **The finish.** The last of the liquid pours in and splashes, and a lid drops on. It takes about 0.6 s and plays
  once, only if you're there to see it. A job that failed shudders instead.
- **Slosh.** Liquid has weight. One damped spring tilts every jar on screen when the window is moved, when files
  land and when a page arrives. It's in `src/lib/feel.ts`, and it stops drawing once it settles.
- **The flood.** While files are held over the window, liquid rises and swells towards them. Blur followed by strong
  contrast is what makes the swell join the surface.
- **Spreading.** A new theme, mode or pour spreads out from where it was picked, using a view transition.
  A style does too, and each of the worlds has an outline of its own for it, from a blossom to a pair of doors: see `src/look/entrances.ts`. None takes longer than 0.7 seconds, and a click ends it.
- **Light on the sidebar** follows the mouse, as if the glass were being turned.
- **Squeezed to fit.** Switching on Fit for Discord squeezes its pill, liquid in Discord's colour pours across from the switch, and the logo jumps as
  it gets there. About 0.7 seconds, only when it's switched on by hand, and then it's calm again, so Export is still the button that stands out.
- **Rows** drop in one after another, at most 0.25 s behind the first, and close up when one leaves. Past 80 files they
  just appear.

## Buttons are keys

The model is an old tape deck: keys in a slot, one of them held down.

- A button has a face and a side you can see under it. Pressing covers the side as the face drops 2px.
- Down takes 40 ms, so it answers at once. Coming back up is on a spring.
- Whatever is selected stays down. The sidebar's tools sit in slots cut into the glass, dip under the mouse,
  and go all the way in when pressed.
- Hovering never looks like a press, except in the sidebar, where a small dip is the hover.
- Buttons on a glass bar have no face, so they dent the bar instead.
- The clickable area grows while a button is held, so a press on its very edge still counts.
- Sounds are off until they're switched on: a soft click down, a lighter one up, and a drop when a file is done.

## Buttons that can't do anything yet

- Leave them pressable and say what's missing, unless the reason is obvious on screen. A grey button looks broken.
- Where one is off, it's a flat key with a label that can still be read, at 4.5:1. It's never just faded.
- An error always shows a message. Nothing fails silently.
- A dialog closes when its page is left, because a hidden dialog still blocks every click.

## The liquid

- A jar is drawn in layers: glass, a far wave, the near wave, bubbles, then light on the glass.
- The gradient runs from a lit surface, through the plain pour, to `--deep`: darker, with the hue turned
  20 degrees, the way real liquids look where they're deep. It's fitted to the level, so a nearly empty
  jar still shows all of it.
- The near and far waves travel in opposite directions. The shading belongs to the jar, so it stays put.
- Bubbles rise only while a job is running, and the level is always the job's real progress.
- The file type sits over the plain part of the gradient, with a thin edge of the same colour behind the letters.

## Empty pages

Each tool's empty page shows what it does, told with jars: a shelf for Convert, a tap for Download, a funnel for
Compress, a cut strip of film for Edit video, a wave with its middle kept for Edit audio, a framed photo for Edit photos,
a page and ink for Edit PDF, a sieve for Remove metadata, three numbered jars for Rename files, and a row of emptying jars for History. They move once as they arrive, then
stay still until files are held over them.

## Files in a list

- A small picture sits beside the jar when there's something to show. Pictures are made two at a time, only for
  rows on screen, so they don't slow the real work down.
- A compressed file shows a tube that drains from its old size to its new one. The bottom bar adds them all up as two jars.
- Taking files off a list can be undone. When files finish while you're on another page, a message takes you back.
- A finished file isn't a dead end. **Continue with** on its row, and in History, lists the tools that can take it, and the presets that can
  start at once. `src/lib/tools.ts` decides which those are, the likeliest first, and the search box uses the same list.
- A right-click, the menu key or Shift+F10 opens what can be done with a row, clip, page or piece of an edit. It's one menu, `src/lib/ContextMenu.svelte`, filled as it
  opens, and its choices call what the buttons call. Nothing is only in there. Over text boxes and selected text the normal copy and paste menu opens.
- When different kinds of files are in the list, each kind gets its own choice for all of its files, so a batch of photos and videos takes two clicks.
- History can be narrowed to one tool, and shows every file a job made. The list is a file of its own, `history.json` in Decant's folder, so it never runs out of room.
- Buttons for the whole list (**Try again**, **Cancel all**, **Clear list**) are only there when they'd do something.
- Up to three messages can be up at once. A plain remark makes way for the next one, but an Undo or a problem stays. They wait while the mouse is over them.

## Finding things

One box finds everything: tools, settings, themes, presets, clips and finished files. It opens with Ctrl+K or the button beside the logo.

- It's there for what people can't see: hidden tools, a setting whose section they don't know, a clip from last week.
- Choosing a setting opens Settings at the right tab, lights it up and puts the keyboard on its control. Choosing a mode, style or theme applies it.
- Matching is in `src/lib/match.ts`: every word has to fit, the start of a name beats the middle, and accents don't matter. Tools come before
  files that fit as well. Other words for the same thing ("gps" for Photo metadata) are in `src/lib/also.ts`. They're English, but names are matched in every language.
- Settings has six tabs, and a box of its own that looks through all of them at once. It knows the same other words.
- Files dropped on a page that doesn't take files, or opened from Windows without saying what for, open the same box with what can be done with
  them. The likeliest is chosen already, so Enter is enough. A PDF on its own skips the question and opens.

## Add-ons

- Anything big that only some people need is an add-on, downloaded when it's asked for. They're listed in `src-tauri/src/addons.rs`, and Settings, the search box and the tools
  that use them all read that one list. An entry needs its official address, size and SHA-256. Without a checksum somebody has checked, it isn't listed.
- A tool still offers its add-on at the moment it's needed. Settings → Add-ons is for seeing what's there, checking it, and getting the space back.
- Each card has a jar that fills as it downloads, and its main button is always the next step: **Install**, **Resume**, **Cancel**, **Verify** or **Repair**. A download that's cut off
  carries on where it stopped.
- Removing one that others need says which, and asks first. When the last add-on that needs a shared part goes, Decant offers to remove that part too.
- A tool that can do without its add-on always does: loudness instead of the speech finder, ffmpeg's noise filter instead of the voice cleaner, the brush instead of the face finder,
  a smooth fill instead of the magic eraser, Windows' voices instead of the AI narrator, the speech model's own English instead of a translator, the processor instead of the graphics card. The offer says what the download adds, and the other way is one click beside it.
- Upscaling and smooth slow motion run as programs of their own, inside a job that ends with them, so the graphics card has all its memory back the moment they're done. Every frame is
  drawn one by one, so there's a limit of two minutes of video, and wherever they're offered it says how long it can take.
- **High detail** sits beside **Background**, the way **Accurate** does for speech. Each kind of cut-out is kept by itself, so going back and forth between them doesn't find the subject again.
- Windows reads text until somebody chooses **Offline OCR**. Where Windows can't read at all, the message comes with a button that gets it and then does what was asked for.
- What needs more than Windows' own machine learning runs on the Modern AI Runtime (`src-tauri/src/ort.rs`). It's loaded when a job starts and let go of when the job ends, so a game gets its video memory back.
- The magic eraser, the translators and the narrator run on the processor. DirectML turns down a step that the eraser and the narrator can't do without, so they take no video memory at all. The eraser's
  model stays open for 20 seconds, because whoever erases one thing usually erases another.
- How words are said comes from dictionaries and rules in `src-tauri/src/phones.rs`, never from eSpeak NG: that's GPL, and Decant is MIT.
- The first four stay in the folders they've always been in, unless another folder is chosen. Across drives, a move copies and checks everything before it deletes anything, and a move that fails is undone.

## Devices nearby

- Sending and receiving speak LocalSend's protocol (`src-tauri/src/lan.rs`), so any phone with that free app will do. Decant has no app of its own for phones.
- **Send to device…** is in **Continue with**, in the menus of finished files, in History and beside a clip. It looks for devices only while its window is open, and never listens itself.
- **Receive from phone** is in Settings → Automation. It's off each time Decant starts, and isn't remembered. While it's on, the sidebar says so, and a click there goes to where it's turned off.
- Somebody has to say yes to every transfer, after seeing who it's from, where, what and how much. No answer in two minutes is a no. The keyboard starts on **Decline**.
- Names come from somebody else, so they're cleaned before they're shown or saved, and nothing is ever replaced. What arrives is marked as coming from outside, as a browser would.
- Only addresses on the person's own network count, in both directions.

## Recipes and watched folders

- A recipe is up to three steps in a row: convert, compress with a preset, remove metadata. They're a numbered list with no boxes or arrows to connect, because
  anything that needs those isn't one job any more.
- It's one job with one jar. Only the last file is saved, and cancelling or failing leaves nothing behind. Whether a file suits a recipe is asked of the engine,
  before anything starts.
- A recipe can be passed on as a file (`.decant-recipe`, plain JSON), with the preset it compresses with. One that comes from somebody else is read strictly (`src/lib/share.ts`): a
  step, format or field that isn't known turns the whole file down, and Decant says which. Names that are taken get a number, so nothing that's there changes.
- Recipes are found in the search box, among what can be done with dropped files, on Convert, after a recording and for a watched folder.
- Several folders can be watched, each with one thing to do. Beside each is the last file it dealt with, or that the folder is missing. Results go in a folder
  named Decant inside it, which isn't watched.

## Windows

- Right-clicking Decant on the taskbar lists four things to do and the last finished files and projects. Those files follow **Save history**: off means none are listed.
- **Open with** comes with the right-click menu. **Send to** is off until it's switched on. All of it is written for the one user, and taken away again with its switch.

## The sidebar

- File tools come in three groups: **Process** makes files into other files, **Edit** opens one and changes it, **Organise** keeps track of them.
  Process is first, so Convert, Download and Compress keep their numbers. The names are small and quiet, and turn into hairlines in the slim sidebar.
- Anyone who has put the tools in an order of their own keeps it. Names only show while each group is together, and Settings can group them again.
- When there are more tools than room, the list fades at the edge that has more, so the last ones never just vanish.
- Ctrl+1 to 9 and Ctrl+0 pick a tool by its place, and Ctrl+Tab goes round them. In an open PDF, Ctrl+0 is still the normal zoom.
- The mouse's side buttons go back and forward, as they do in a browser or a folder, and so does Alt with an arrow. An open clip goes back to all clips first,
  even if it was opened from a message on another page, because that's where people expect to be. Going from one clip to the next isn't a step of its own.
  They do nothing while a question is open, so an answer is never skipped by accident.
- The **?** beside Settings lists every shortcut that works where you are. In a tall window the ones for the open tool are in the sidebar too.
- Tools are put in order by dragging, or with the buttons beside them.

## Recording

- Recording, clips and the microphone are off until they're switched on, and it's never a secret that they're on: a dot on the
  sidebar, a drop by the clock, and a red taskbar button while a recording runs.
- The preview is live, because a still picture can't show that the right thing is picked. It's drawn at the size it's shown, only while
  someone can see it, at the recording's own speed up to 30 fps, or 15 in performance mode and 10 while a game is in front. While
  other windows hide Decant it's 2, and it ends the moment a recording starts or the page is left.
- Nothing is drawn around what's recorded. Windows 10 can't hide its yellow border, so displays are captured there with Desktop Duplication,
  which has none. It can't do single windows, and the page says so when one is picked.
- The key that saves a clip is the first thing on the instant replay page, as large as a key. It's also where it's changed: press it, then press the new one.
  It isn't repeated further down, because one setting in two places makes people wonder which one counts.
- One key works in every program, and only while there's something for it to do, so Decant doesn't take keys from other programs. While a
  new one is being chosen, pressing the old one does nothing else. Outside games, a key with Ctrl or Alt held is someone else's shortcut.
- The card that says a clip is saved sits in the top right corner of the display being played on, at that display's own scale. It shows a
  frame of the clip, a tick that draws itself, and the app's icon. It never takes the keyboard, lets clicks through to a game, and isn't in the recording.
- A clip also has a sound, with a switch of its own, because a game can cover the card.
- The microphone is kept on a track of its own beside the PC's sound. Track 1 is the mix, so any player plays the whole thing.
- Closing the window asks whether to stop or carry on out of sight. It never just throws a recording away.
- The page says what's going on while nothing is saved yet: how loud the microphone and the PC are, which game is found, how much replay is ready and
  how big the clips folder is. Levels come about 15 times a second, and the devices are only opened for them while the page is on screen.
  A microphone that's on but silent for five seconds says so, because that's found out too late otherwise.
- What people change often is in the open. The rest is under "Video, audio & shortcuts", which says what's chosen without being opened.
- A third key marks a moment, and has no key until one is chosen. Marks go in a small file beside the video, `<name>.markers.json`, which is renamed and deleted with it.
- Loud moments can be marked as well, which is off until it's switched on. It's worked out from the sound that's being recorded: 12 dB over the last while. Nothing looks inside a game.
- A countdown is off until it's switched on. Pressing the same key or button again calls it off.

## Clips

- Clips and recording have an area of their own at the top of the sidebar: two large keys in the accent colour's light, with the two shortcuts
  that work in any app under them. People come back to these every time they play, and to the file tools only when there's a file to deal with.
- The page is a wall of pictures, because that's how people recognise a clip. Resting on one plays it without sound.
- A click makes a clip large, over the whole window, and plays it. Most of the time people only want to watch. It grows out of its card and goes back into it,
  and a click anywhere beside it, Esc or the mouse's back button closes it. There's always room beside the picture to click on.
- **Edit clip** is the one coloured button there. It opens the trimmer at the moment that was being watched.
- F, a double click or the button fills the display, in the trimmer as well. The controls go away while it plays and nothing is touched.
  Back leaves full screen first, then the clip.
- Each clip is filed under its game. The name comes from the game's shop (Steam, Epic or Xbox), then a short list of well-known games, then the
  window's title. It can be put right by hand, and it's remembered by the moment the clip was taken, so renamed clips and copies keep it.
- A game's icon stands beside its name, because people know it at a glance. It's read from the game's own files, checked against Steam's
  picture if there is one, and kept, so it's still there when the game isn't. A game without one gets its first letter.
- The folder is the library. Nothing is moved or kept in a database, so clips deleted or added in File Explorer are simply gone or there.
  What's been looked up about a clip, and its picture, are kept in `clip-cache` to open faster. That can be deleted at any time.
- Flags on the bar are marks. A full flag was made by hand, and a small hollow one was only loud. `]` goes to the next, and one press keeps ten seconds on both sides.
- One bar trims, and each audio track has a mute button beside its own wave. What's muted is silent at once. Anything more is Edit video's job.
- Cards hold their pictures only while they're on screen or nearly, so thousands of clips scroll like ten. No more than about 80 cards are on the page at once (`src/clips/grid.ts`). A track is only copied out of a clip once one is muted.
- Cutting only the end, or only muting, copies the picture as it is. Cutting the start makes the picture again, to the frame.
- Saving always makes a new clip. Deleting asks first, and goes to the Recycle Bin.
- The clips folder has no limit until one is set. Then, after each new recording, the oldest videos Decant made go to the Recycle Bin. Starred ones, ones that
  are open or in an unfinished edit, and anything Decant didn't make are never touched.

## The editors

Edit video and Edit audio are one timeline (`src/edit`). Video and its own sound sit on top, and every added sound gets a lane of its own.

- The cutting tool is a dotted line that runs through every lane. Click to split, drag to cut a part out. Keys: S, C, Space, Delete, I and O, Ctrl+Z.
  What will go is marked only on what it goes from: the video with its own sound, or the one added sound under the pointer.
- Pieces can be picked with the arrow keys and moved with Alt and an arrow.
- Sound is drawn as rounded bars, green to amber to red by loudness, so peaks show without reading a scale.
- Edits save themselves a moment after every change, in `src/edit/drafts.svelte.ts`. The last five of each kind are offered on the empty page until they're
  exported or discarded, so nothing has to be asked when Decant closes. A file that was only opened isn't an edit. If files are missing, what's left opens as a
  new edit and the whole one stays in the list, because the files may be on a drive that isn't plugged in.
- A project (`.decant`) is the same edit in a file of its own, for keeping or moving. It points at the videos and never holds them. One that has moved is looked
  for beside the project first, and only then asked about. An edit that came from a project isn't saved over it until Save is pressed.
- Files can be dropped in two places: "Join at the end" and "Add on its own track".
- Removing vocals asks once: download an AI model (59 MB), or use the basic method that needs nothing. The choice is remembered, and **Method** beside it is always there to switch. When the basic method can't do it, as with mono audio, Decant uses the model if it's there and offers it if it isn't. One pass makes both the music and the voice, so changing between them is instant. It runs on the graphics card when that's quicker, otherwise on the processor, and lets go of the memory afterwards.
- **Clean voice** works the same way, with a strength beside it. It can go on top of removed vocals, and a clip that's added later is cleaned too. The track plays as it came until that's done.
- **Cut dead air** listens for speech and cuts everything longer than 0.8 seconds in which nobody speaks, in one step to undo. It doesn't write anything down first. A clip with no speech in it at all is left alone, because it's there for something else.
- Captions show one short line with each word lighting up. They're off until someone finds the voices and switches them on.
- **Caption style** has five looks, a place, a size and a colour for the word that's said. The preview and the exported video are drawn from the same numbers (`src/edit/style.ts` and
  `script()` in `src-tauri/src/edit.rs`). Classic is what captions always looked like, so older edits don't change.
- **Speed** belongs to a clip, and its sound keeps its pitch. A slow clip is longer on the timeline, and captions, markers and cuts follow. **Smooth** draws new frames, which shows only in
  the exported video, because it can't be done as it plays. Without the add-on the same frames are shown for longer.
- **Colour**, **Frame rate** and **Upscale** go for the whole video. Colour is a table that every pixel is looked up in: four of Decant's own, worked out when they're needed, or a `.cube` file
  of somebody's. The preview uses the same table on the graphics card, so what's seen is what's exported.
- In Clips, **Slow-mo highlight** takes what was trimmed to, or three seconds on both sides of the nearest marker, and saves it as a new clip.
- **Translate captions…** goes by the sentence, and each keeps its time, as one step to undo. Spanish, French and German are translated from English. English is heard afresh from what's spoken, which needs no translator.
  In Convert the same languages are in the list of formats. A subtitle file keeps its numbers, its times and its kind, and gets the language in its name: `film.es.srt`.
- **Generate voiceover** reads a script aloud and puts it on a lane of its own, named after its first words. The AI voices read English, and Windows' voices are in the same list. The files are in `voiceovers` in
  Decant's data folder. They're never cleared, because an edit or a project only remembers where its sounds are.
- The words are part of the edit, so correcting one can be undone like anything else. Cutting a line or all the pauses cuts the video there, in one step.
- In Edit photos, crop, turn, light and the privacy brush belong to one photo and can be undone. Background, watermark, size and format go for all of them.
  The brush works from the finished pixels, so what it covers isn't in the saved file. Hold Space to see the photo as it was.
- **Blur faces** and **Blur text** hide everything they find, and draw a box round each. A click shows one again, or hides it. They're strokes of the privacy brush, so they're saved and undone like any other.
  The page says to look the photo over, because something can always be missed.
- **Erase** is a brush like the other, on the same undo steps. What's brushed is filled in when the brush is lifted, from a square round it at the photo's full size, so the rest of the photo keeps every
  pixel it had. Everything that's erased goes before anything that's hidden. What's shown is what's saved: both come from `src-tauri/src/erase.rs`.
- A PDF is as big as it is, and every change goes through all of it. So strokes that follow one another go in together when the pen rests, as one
  step to undo, and are on the page the moment they're drawn. Redacting many pages is one step too: all of them or none.
- Email addresses, phone numbers, cards and ID numbers can be found by their shape. What's found is only boxed. Somebody looks it over, takes boxes off, and then redacts.
- Older steps of a PDF are packed smaller once they take over 50 MB of memory, and the ones that can't be packed wait on the drive.
- Text read from a scan can be selected and copied like any other, but not moved or changed, because what's seen is the picture.
- Discord's own mark and colour are on the switch that's about Discord, and nowhere else. They're its mark, its edge and the switch itself, never a solid
  block, so Export is the one button that stands out.
- In the PDF editor, what's used less goes under **More** when the name of the file would have to make way for it, and the small pages at the side
  fold away in a narrow window. The button at the left brings them back.

## Opening, first setup and tour

- The window opens as one sheet of the sidebar's glass. The D fills, the name arrives, and the sheet draws in to become the sidebar: about 1.4 seconds.
  Any click or key takes it away at once. It's skipped for files opened from Windows, for reduced motion, in Performance mode, and when it's switched off.
- The first setup has four steps and can be skipped from every one. Choices take effect at once, so the window itself is the preview.
  Tools can be picked one by one, or with one press: Gamer and clips, File toolkit or All tools.
- The tour points at up to five things, and leaves out what's been hidden. Both can be started again from Settings.
- The shortcuts that work in other apps are always in the sidebar, under Clips and Record. Each has its sign, so it's found without reading: a green disk saves a clip,
  a red dot records, an amber flag marks a moment. Only the signs are coloured. The dot has a pale ring where the sidebar's glass is too close to red.
- A shortcut can be almost any key. Keys that do something elsewhere, such as ` or Insert, are listened for and never taken from other apps, and the
  settings say that typing one saves a clip too. Keys that are pressed all the time need Ctrl or Alt. A key that can't be used says so.

## Window sizes

Down to 520 by 440. Pages are measured by their own width, not the window's, so text size and the sidebar count too. Under 58 em, and never
above 920 px, the sidebar shows icons only, under 50 em options move from beside the work to underneath it, and under 36 em a page's buttons go below its title.
Lists and history stop at 104 em and sit in the middle, because a row that crosses a whole big display is hard to follow. Settings is one column of at most 60 em. Editors, Clips and Record use all the room.
With a game filling one display, Decant opens on another.

## Type

Every look has its own type, so changing the look changes the voice as well as the surface:

| Look | Titles | Everything else |
|---|---|---|
| Glass | Familjen Grotesk | Segoe UI Variable |
| Plain | Segoe UI Variable | Segoe UI Variable |
| Paper | Literata | Segoe UI Variable |
| Deck | Bahnschrift | Segoe UI Variable |
| Clay | Nunito | Segoe UI Variable |
| Pixel | Jersey 15 | Jersey 15 |
| Glow | Exo 2 | Segoe UI Variable |

Segoe UI Variable is the Windows 11 system font, so small text stays sharp and feels native. Sizes, percentages and times use
tabular figures so they don't jiggle while they count. Chinese, Japanese and Korean use Windows' own fonts in every look, because
none of the title fonts has those characters. Russian and Ukrainian fall back where a title font lacks Cyrillic.

## Languages

Fifteen, following Windows unless one is picked. English is written in the code as whole sentences, and each language is one file
of translations: see [TRANSLATING.md](TRANSLATING.md). Sentences are never glued together from pieces, counts use each language's
own plural rules, and every page is checked at the smallest window in every language. Theme names stay as they are, like the names of paints.

Layout is written with start and end, never left and right, so a language read from the right turns the whole window round, with the window's buttons and
anything that slides. Motion along a line is multiplied by `--way`. Time still runs to the right, so timelines, trim bars, meters and shortcuts stay as they are.

## Slower PCs

Performance mode removes live blur, wide shadows, moving light and endless animation. On Auto it's used on PCs with two processor
cores, under 5 GB of memory or no graphics chip, in remote sessions, and while battery saver is on. Outside it, liquid and highlights
move at the screen's own rate, by sliding finished layers rather than redrawing them. Nothing moves when nothing is happening.

Only the page Decant opens on is loaded at the start. The others follow as soon as it's quiet, or when the mouse reaches their tool, so switching is
still instant. A look's font is loaded when the look is chosen.

## What can be customised

Light, Ash, Dark, Onyx, or matching Windows. Theme and pour, including any custom pour colour. Contrast, glass effects,
corner roundness, spacing, text size, motion, sounds, file previews, the app icon, the opening animation, a slim or full sidebar, performance mode, language, the order of the tools and which ones
show, the tool Decant opens with, where each tool saves, where add-ons are kept, and how many jobs run at once.

## Rules

- Files are checked the moment they're added, and a problem is shown on that file's own row with
  what to do about it.
- Dragging always has a button that does the same thing. Resting on a tool in the sidebar while dragging opens it.
- Originals are never changed or overwritten. Only the PDF editor's Save replaces a file, and Rename changes only names and can be undone.
- Buttons say what will happen: "Convert 4 files", not "Start".
- Anything that acts by itself is off until it's switched on, says what it did in the same list as
  everything else, and never touches the files it was given. The exceptions are the right-click menu (one **Decant** entry with everything in it)
  and looking for new versions, which are on and can be switched off.
- Everything works from the keyboard, with a visible focus ring.
- Motion only shows progress or a change of state, and it stops when Windows asks for less motion.

## References

- Apple's [materials guidance](https://developer.apple.com/design/human-interface-guidelines/materials),
  [Adopting Liquid Glass](https://developer.apple.com/documentation/TechnologyOverviews/adopting-liquid-glass)
  and [Get to know the new design system](https://developer.apple.com/videos/play/wwdc2025/356): glass
  is for controls and navigation, not content, and shapes nest around a shared centre.
- [Liquid Glass with CSS and SVG](https://kube.io/blog/liquid-glass-css-svg/), for the refraction, and
  [CSS-Tricks on Liquid Glass](https://css-tricks.com/getting-clarity-on-apples-liquid-glass/), for where it
  goes wrong for people who need contrast.
- Microsoft on [Mica](https://learn.microsoft.com/windows/apps/design/style/mica) and
  [Acrylic](https://learn.microsoft.com/windows/apps/design/style/acrylic).
- [Windows 11 design principles](https://learn.microsoft.com/windows/apps/design/design-principles):
  calm, familiar, and quiet long-lived surfaces.
- [Windows title bar guidance](https://learn.microsoft.com/windows/apps/design/basics/titlebar-design)
- [Snap layouts in a frameless Tauri app](https://dev.to/zbrooklyn/windows-11-snap-layouts-in-a-frameless-tauri-app-the-part-every-guide-gets-wrong-2fjh):
  why the maximise button needs a native window over it.
- [Creative Gooey Effects](https://tympanus.net/codrops/2015/03/10/creative-gooey-effects/), for liquid that joins
  itself, and Chrome's guide to [same-document transitions](https://developer.chrome.com/docs/web-platform/view-transitions/same-document),
  for the spread.
- Subframe's motion examples, for [light that follows the pointer](https://www.subframe.com/motion/spotlight-card) and
  [staggered arrivals](https://www.subframe.com/motion/animated-group).
- [Siemens iX upload guide](https://ix.siemens.io/docs/components/upload/guide): show each file's
  state on the file, and keep pop-up messages for things that aren't about one file.
- [Uploadcare on file uploader UX](https://uploadcare.com/blog/file-uploader-ux-best-practices/) and
  [Filestack on upload states](https://blog.filestack.com/upload-file-ui-design-components-states-and-errors/):
  check files on drop, always offer a browse button, write errors people can act on.
- [Dabbit](https://dabbit.app/), [Pip](https://pipdot.app/) and [Congrue](https://www.congrue.ai/), for
  how far one accent, solid colour and confident type can carry a small app.

## Looks

A look changes what Decant is made of: materials, type for titles, icons, the logo, jars, window buttons, sounds and movement. The seven that are always there never change layout, wording, sizes or
shortcuts, so nobody has to learn the app again after switching. Any look goes with any theme and any mode, and choosing one also sets the corner rounding it was drawn for. Styles that go further are
[worlds](#worlds).

| Look | Made of | Pressing | Choosing a tool | A page arrives | Files held over the page | Icons |
| --- | --- | --- | --- | --- | --- | --- |
| Glass | Coloured glass and liquid | Keys sink and spring back | The highlight draws itself in like a drop, and light runs over where it lands | Light runs over it | Rings spread across it | Lucide |
| Plain | Flat Windows surfaces | The face dims | The tile is there at once, only its mark travels | Short and plain | The level rises, without a wave | Fluent |
| Paper | Ink lines, a serif, a marker pen | Slides onto its shadow | The marker is drawn across it | Slides in sideways | The marker hatches it | Material Symbols Sharp, outlined |
| Deck | Metal, deep keys, a lamp beside the tool that's on | Travels 3 px | The old key springs up, then the new one catches and its lamp warms up | Seats itself like a cassette | Its meter climbs, a bar at a time | Material Symbols Sharp, filled |
| Clay | Soft, round and puffed up | Squashes flat and wide | The highlight is thrown there and lands soft | A bigger bounce | The liquid rises | MingCute |
| Pixel | Two-pixel lines and square corners | Jumps 2 px | The highlight hops there in four frames | Drawn from the top in rows of blocks | The liquid rises | Pixelarticons |
| Glow | Lit outlines on near-black | The tube brightens | Its tube strikes, from both ends | Fades in | The liquid rises | Lucide |

- **Where they live:** `src/look/looks.ts` lists them, `looks.css` has one block for each, `voices/` has their sounds, and `icons.json` is made by `scripts/icons.mjs` from open families.
- **Style packs** (`.decant-look`) change a look's colours, corners, letters, jar, sounds and movement, and come from anybody. [PACKS.md](PACKS.md) says what one can hold. Nothing in one is run
  or put on the page as it was written, and one that couldn't be read in some theme or mode isn't put on. Taking off or deleting the one in use goes back to Glass.
- **The logo** is the same in every look, in another material: seven drawings of it are in `src/look/logos/`. The D is always a vessel, and its liquid is the work that's been done. It has to read as a D with
  next to nothing in it, half full, and full, and at 16 pixels by itself. **Match theme** draws the app icon from the one that's on.
- **Adding an icon:** put it in `src/look/icons.ts` and in the table in `scripts/icons.mjs`, then run the script. It stops if any family lacks a match.
- **Sounds** are recipes, not files. `node --test tests/sounds.test.ts` checks every one for loudness, length and clicks, so no look is louder than another. They're off until switched on.
- **Contrast** is checked by `node --test tests/themes.test.ts`, which reads the real style sheets in every look, mode and theme, with and without more contrast. Text is at least 4.5:1, and edges and marks that say something are at least 3:1.

## Worlds

A world is a style that isn't only another material but another place. Ten of them, and E-Ink, are in Settings → Add-ons → Styles, each with a photograph of itself, and one press puts one on. They're what somebody
chooses for the fun of it, so they may do what a look may not: lay out the tools along the top or the bottom, draw the frames by hand, have scenery behind the page.

| World | The tools are | Choosing one | A page arrives | The style itself arrives | Layout |
| --- | --- | --- | --- | --- | --- |
| Sakura | Strips of a shop curtain | A blossom rolls along to it | The curtain parts | A blossom opens | Top |
| Ocean | Bubbles on the waves | It bobs up through the surface | The view dips under | The water rises | Bottom |
| Parchment | The contents of an old book | The bookmark slides | The page is turned | A page is turned over | Side |
| Stained Glass | Panes in a leaded window | The sun moves behind it | Light sweeps the wall | A lozenge grows | Side |
| Star Atlas | A constellation | Light runs along its line | The astrolabe turns | An eclipse ends | Side |
| Comic | Panels that lock together | It leaps out of its panel | The panel slams in | A burst | Side |
| Metro | Stations on a line | The train goes there | The sign flaps over | Doors slide open | Side |
| Art Deco | Floors over a lift | The needle swings | The doors part | A fan unfolds | Top |
| Campfire | Boards on a signpost | The board swings, lit | The forest pans | Flames climb | Side |
| Northern Lights | Blocks of ice | The lantern slides through them | Blown snow | A curtain of light falls | Bottom |
| E-Ink | The contents of an e-reader | The tab inverts | A partial refresh | Line by line | Top |

What keeps them good to work in:

- **The work stays quiet.** Scenery is loudest at the edges and nearly gone behind files and words. Nothing in it ever takes a click or is needed for anything.
- **Everything stays where somebody would look for it.** The tools are in the same order with the same names, Clips and Record come first, and the shortcuts for Save clip and Record can always be seen.
- **Nobody waits.** What was clicked can be used at once, a page is there in under 0.4 seconds, a press answers in under 50 ms, and springs overshoot only a little.
- **Movement can be turned off** three ways: all of it, only the scenery (**Moving scenery**), or whatever a slow PC can't do (**Performance mode**). Each leaves a good still picture. Scenery rests by itself while
  the window is behind another one, while there's a game, and during a recording.
- **Any theme, any accent.** A world brings its own page colours and a first colour for the liquid, and the accent can still be anything.
- **Four modes are four times of day**, not one picture in four tints. Onyx is black, and only what shines is left.

How they're made:

- Everything for one is in files that start with its id, in `src/look/worlds/`: `ocean.ts` says what it is, `ocean.css` changes the page, `Ocean.svelte` is behind it, `OceanFront.svelte` is in the sidebar,
  and `ocean.logo.ts` is its logo. They're found by their names and fetched when they're first worn, so a style nobody uses costs nothing.
- The drawings are made by scripts in `scripts/worlds/`, with brushes, pens and seeded chance, and not one of them is a picture from somewhere else. `pen.mjs` has the tools, and `icons.mjs` turns Lucide's icons
  into each world's own hand.
- `src/look/worlds/moves.svelte.ts` tells a world that a page has changed or a file is ready. It says nothing when movement is off.
- Frames with colours in them go through `src/look/worlds/ink.ts`, because CSS can't reach into a picture.
- A sheet stays on the page once it's been fetched, so every rule in it starts with the world's own name, and so does every animation. `node --test tests/worlds.test.ts` checks that, and that nothing is missing.
