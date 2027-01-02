// Collects the few icons the app uses from each open family into src/look/icons.json, one family per look.
// Run it after changing the table: npm i --no-save @iconify-json/{fluent,pixelarticons,material-symbols,mingcute}, then node scripts/icons.mjs [folder with node_modules]
// Names on the left are Lucide's, which the code uses and the Glass and Neon looks show.
import { readFileSync, writeFileSync } from 'node:fs'
const from = process.argv[2] ?? '.'
const load = (n) => JSON.parse(readFileSync(`${from}/node_modules/@iconify-json/${n}/icons.json`, 'utf8'))
//            Fluent (Plain)            Pixelarticons       Material Symbols Sharp     MingCute (Clay)
const TABLE = `
Plus          add                       plus                add                        add
X             dismiss                   close               close                      close
Scissors      cut                       cut                 content-cut                scissors
Minimize2     arrow-minimize            collapse            close-fullscreen           fullscreen-exit-2
FolderOpen    folder-open               folder              folder-open                folder-open
Undo2         arrow-undo                undo                undo                       back-2
Redo2         arrow-redo                redo                redo                       forward-2
Square        stop                      square              stop                       square
Save          save                      save                save                       save
RotateCw      arrow-rotate-clockwise    redo                rotate-right               refresh-1
RotateCcw     arrow-counterclockwise    undo                replay                     back-2
Play          play                      play                play-arrow                 play
Pause         pause                     pause               pause                      pause
ExternalLink  open                      external-link       open-in-new                external-link
Circle        circle                    circle              circle                     round
ArrowRight    arrow-right               arrow-right         arrow-forward              arrow-right
ArrowLeft     arrow-left                arrow-left          arrow-back                 arrow-left
ArrowUp       arrow-up                  arrow-up            arrow-upward               arrow-up
ArrowDown     arrow-down                arrow-down          arrow-downward             arrow-down
ArrowUpCircle arrow-circle-up           arrow-up-box        arrow-circle-up            arrow-up-circle
ChevronDown   chevron-down              chevron-down        keyboard-arrow-down        down
Type          text-t                    art-text            title                      text
Trash2        delete                    trash               delete                     delete-2
TextCursorInput rename                  text-cursor-input   drive-file-rename-outline  textbox
Slash         line                      minus               pen-size-2                 minus-line
Smartphone    phone                     smartphone          smartphone                 cellphone
Signature     signature                 pen-square          signature                  signature
ShieldCheck   shield-checkmark          shield              verified-user              safe-shield-2
Settings2     options                   sliders             tune                       settings-6
Printer       print                     printer             print                      printer
Search        search                    search              search                     search-2
Repeat        arrow-sync                repeat              swap-horiz                 repeat
RefreshCw     arrow-clockwise           reload              refresh                    refresh-2
Pencil        edit                      edit                edit                       edit-2
Eraser        eraser                    eraser              ink-eraser                 eraser
Languages     translate                 languages           translate                  translate-2
Clapperboard  movies-and-tv             movie               movie                      movie
Star          star                      star                star                       star
MousePointer2 cursor                    cursor-minimal      arrow-selector-tool        cursor
MonitorDot    record                    radio-on            screen-record              record-mail
Monitor       desktop                   monitor             desktop-windows            display
Minus         subtract                  minus               remove                     minimize
LockOpen      lock-open                 unlock              lock-open                  unlock
Lock          lock-closed               lock                lock                       lock
LoaderCircle  spinner-ios               loader              progress-activity          loading-3
Italic        text-italic               italic              format-italic              italic
Bold          text-bold                 bold                format-bold                bold
Images        image-multiple            images              photo-library              photo-album
ImagePlus     image-add                 image-plus          add-photo-alternate        pic-2
Image         image                     image               image                      pic
History       history                   clock               history                    history
Highlighter   highlight                 highlighter         ink-highlighter            mark-pen
FolderPlus    folder-add                folder-plus         create-new-folder          new-folder
FlipVertical2 flip-horizontal           flip-to-front       flip                       flip-horizontal
FileX         document-dismiss          file-off            scan-delete                file-x-corner
FileText      document-text             file-text           description                document
FilePlus2     document-add              file-plus           note-add                   file-new
EyeOff        eye-off                   eye-off             visibility-off             eye-close
ScanFace      scan-person               smile               familiar-face-and-zone     faceid
Download      arrow-download            download            download                   download-2
Crop          crop                      crop                crop                       crop
Copy          copy                      copy                content-copy               copy-2
ClipboardPaste clipboard-paste          clipboard           content-paste              paste
Check         checkmark                 check               check                      check
AudioLines    device-eq                 audio-waveform      graphic-eq                 voice
Captions      closed-caption            subtitles           closed-caption             subtitle
MicVocal      mic                       mic                 mic                        mic
Music         music-note-2              music               music-note                 music
SquareSplitHorizontal split-vertical    layout-columns      split-scene                columns-2
Volume2       speaker-2                 volume-2            volume-up                  volume
VolumeX       speaker-mute              volume-x            volume-off                 volume-off
ZoomIn        zoom-in                   zoom-in             zoom-in                    zoom-in
ZoomOut       zoom-out                  zoom-out            zoom-out                   zoom-out
AppWindow     window                    app-windows         select-window-2            app-window
Maximize      drawn                     drawn               drawn                      drawn
Minimize      drawn                     drawn               drawn                      drawn
Flag          drawn                     drawn               drawn                      drawn
`.trim().split('\n').map((l) => l.trim().split(/\s+/))
// Drawn for Decant, where a family has nothing that fits.
const OWN = {
  plain: {
    Maximize: '<path fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" d="M3.500 7.500V5A1.500 1.500 0 0 1 5 3.500h2.500M12.500 3.500H15A1.500 1.500 0 0 1 16.500 5v2.500M16.500 12.500V15a1.500 1.500 0 0 1-1.500 1.500h-2.500M7.500 16.500H5A1.500 1.500 0 0 1 3.500 15v-2.500"/>',
    Minimize: '<path fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" d="M7.500 3.500V6A1.500 1.500 0 0 1 6 7.500H3.500M16.500 7.500H14A1.500 1.500 0 0 1 12.500 6V3.500M12.500 16.500V14a1.500 1.500 0 0 1 1.500-1.500h2.500M3.500 12.500H6A1.500 1.500 0 0 1 7.500 14v2.500"/>',
    Flag: '<path fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" d="M4.500 17.500v-14h11.200a.4.4 0 0 1 .3.700L13.500 7.500l2.500 3.300a.4.4 0 0 1-.3.700H4.500"/>',
  },
  paper: {
    Square: '<rect x="4" y="4" width="16" height="16" rx="0" fill="none" stroke="currentColor" stroke-width="2"/>',
    Maximize: '<path fill="currentColor" d="M3 3h7v2H5v5H3zm11 0h7v7h-2V5h-5zM3 14h2v5h5v2H3zm16 0h2v7h-7v-2h5z"/>',
    Minimize: '<path fill="currentColor" d="M8 3h2v7H3V8h5zm6 0h2v5h5v2h-7zM3 14h7v7H8v-5H3zm11 0h7v2h-5v5h-2z"/>',
    Flag: '<path fill="currentColor" d="M5 3h8.400l.6 2.200H20V15h-6.400l-.6-2.200H7V21H5zm2 2v5.800h7.500l.6 2.200H18V7.200h-5.600L11.800 5z"/>',
  },
  deck: {
    Square: '<rect x="4" y="4" width="16" height="16" rx="0" fill="none" stroke="currentColor" stroke-width="2.4"/>', Circle: '<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="2.4"/>',
    Maximize: '<path fill="currentColor" d="M3 3h7.500v2.800H5.800v4.700H3zm10.500 0H21v7.500h-2.800V5.800h-4.700zM3 13.500h2.800v4.700h4.700V21H3zm15.200 0H21V21h-7.500v-2.800h4.700z"/>',
    Minimize: '<path fill="currentColor" d="M7.700 3h2.800v7.500H3V7.700h4.700zm5.800 0h2.800v4.700H21v2.800h-7.500zM3 13.500h7.500V21H7.700v-4.700H3zm10.500 0H21v2.800h-4.700V21h-2.800z"/>',
    Flag: '<path fill="currentColor" d="M5 3h15l-3.500 5 3.500 5H7.800v8H5z"/>',
  },
  pixel: {
    Maximize: '<path fill="currentColor" d="M3 3h8v2H5v6H3zm10 0h8v8h-2V5h-6zM3 13h2v6h6v2H3zm16 0h2v8h-8v-2h6z"/>',
    Minimize: '<path fill="currentColor" d="M8 3h2v7H3V8h5zm6 0h2v5h5v2h-7zM3 14h7v7H8v-5H3zm11 0h7v2h-5v5h-2z"/>',
    Flag: '<path fill="currentColor" d="M5 3h14v2h-2v2h-2v2h2v2h2v2H7v8H5zm2 2v6h8V9h-2V7h2V5z"/>',
    Slash: '<path fill="currentColor" d="M18 4h2v4h-2v2h-2v2h-2v2h-2v2h-2v2H8v2H4v-2h2v-2h2v-2h2v-2h2v-2h2V8h2V6h2z"/>',
    Type: '<path fill="currentColor" d="M5 4h14v5h-2V6h-4v12h2v2H9v-2h2V6H7v3H5z"/>',
    MonitorDot: '<path fill="currentColor" fill-rule="evenodd" d="M8 3h8v2h2v2h2v10h-2v2h-2v2H8v-2H6v-2H4V7h2V5h2zm0 4H6v10h2v2h8v-2h2V7h-2V5H8zm2 1h4v2h2v4h-2v2h-4v-2H8v-4h2z"/>',
    Bold: '<path fill="currentColor" fill-rule="evenodd" d="M6 4h10v2h2v4h-2v2h2v6h-2v2H6zm4 4v2h4V8zm0 6v2h4v-2z"/>',
    Italic: '<path fill="currentColor" d="M10 4h8v2h-3v4h-2v4h-2v4h3v2H6v-2h3v-4h2v-4h2V6h-3z"/>',
    Highlighter: '<path fill="currentColor" d="M14 4h4v2h2v4h-2v2h-2v2h-2v2h-4v2H4v-2h2v-4h2v-2h2V8h2V6h2zM4 20h16v2H4z"/>',
  },
  clay: {
    Maximize: '<path fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" d="M4 9V6.500A2.500 2.500 0 0 1 6.500 4H9M15 4h2.500A2.500 2.500 0 0 1 20 6.500V9M20 15v2.500a2.500 2.500 0 0 1-2.500 2.500H15M9 20H6.500A2.500 2.500 0 0 1 4 17.500V15"/>',
    Minimize: '<path fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" d="M9 4v2.500A2.500 2.500 0 0 1 6.500 9H4M20 9h-2.500A2.500 2.500 0 0 1 15 6.500V4M15 20v-2.500a2.500 2.500 0 0 1 2.500-2.500H20M4 15h2.500A2.500 2.500 0 0 1 9 17.500V20"/>',
    Flag: '<path fill="currentColor" d="M5.500 2A1.500 1.500 0 0 1 7 3.500h10.400c1.700 0 2.600 2 1.500 3.300L17 9l1.900 2.200c1.100 1.300.2 3.300-1.500 3.300H7v6a1.500 1.500 0 0 1-3 0v-17A1.500 1.500 0 0 1 5.500 2z"/>',
    Square: '<rect x="4" y="4" width="16" height="16" rx="4" fill="none" stroke="currentColor" stroke-width="3"/>',
    Circle: '<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="3"/>',
    Highlighter: '<path fill="currentColor" d="M14.6 3.3a2 2 0 0 1 2.800 0l3.300 3.300a2 2 0 0 1 0 2.800l-7.400 7.400a2 2 0 0 1-1.400.6H9.500l-1.100 1.100a1.500 1.500 0 0 1-1 .4H4.600a1 1 0 0 1-.7-1.700l2.700-2.700v-2.400a2 2 0 0 1 .6-1.400zM14 20h6a1.500 1.500 0 0 1 0 3h-6a1.500 1.500 0 0 1 0-3z"/>',
    FlipVertical2: '<path fill="currentColor" d="M9.500 5.300v13.400a1.300 1.300 0 0 1-1.300 1.300H3.400a1.300 1.300 0 0 1-1.200-1.800L7 4.800c.6-1.300 2.500-.9 2.500.5zM14.500 5.300v13.400c0 .7.600 1.300 1.300 1.300h4.800a1.300 1.300 0 0 0 1.200-1.800L17 4.800c-.6-1.300-2.500-.9-2.500.5z"/>',
    MonitorDot: '<path fill="currentColor" fill-rule="evenodd" d="M12 2a10 10 0 1 1 0 20 10 10 0 0 1 0-20zm0 3a7 7 0 1 0 0 14 7 7 0 0 0 0-14zm0 3a4 4 0 1 1 0 8 4 4 0 0 1 0-8z"/>',
    Printer: '<path fill="currentColor" fill-rule="evenodd" d="M8 2.500h8A1.500 1.500 0 0 1 17.500 4v2.500H19a3 3 0 0 1 3 3V15a3 3 0 0 1-3 3h-1.500v2a1.500 1.500 0 0 1-1.500 1.500H8A1.500 1.500 0 0 1 6.500 20v-2H5a3 3 0 0 1-3-3V9.500a3 3 0 0 1 3-3h1.500V4A1.500 1.500 0 0 1 8 2.500zM9.500 14v4.500h5V14zM17.500 9a1.300 1.300 0 1 0 0 2.600 1.300 1.300 0 0 0 0-2.600z"/>',
    Slash: '<path fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" d="M6 18 18 6"/>',
    Crop: '<path fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" d="M7 3v14h14M3 7h14v14"/>',
  },
}
const F = { plain: ['fluent', 1, ['-20-regular'], 20], pixel: ['pixelarticons', 2, [''], 24], paper: ['material-symbols', 3, ['-outline-sharp', '-sharp'], 24], deck: ['material-symbols', 3, ['-sharp', '-outline-sharp'], 24], clay: ['mingcute', 4, ['-fill', ''], 24] }
const out = {}, lost = []
for (const [look, [pack, col, ends, box]] of Object.entries(F)) {
  const d = load(pack), all = { ...d.icons, ...d.aliases }
  const get = (n) => { const i = all[n]; return i?.parent ? { ...get(i.parent), ...i } : i }
  out[look] = { box, draw: {} }
  for (const row of TABLE) {
    if (OWN[look]?.[row[0]]) { out[look].draw[row[0]] = OWN[look][row[0]]; continue }
    const hit = ends.map((e) => row[col] + e).find((n) => get(n))
    if (!hit) { lost.push(`${look} ${row[0]}: ${row[col]} → ${Object.keys(d.icons).filter((n) => n.includes(row[col].split('-')[0]) && ends.some((e) => e && n.endsWith(e) || !e)).sort((a, b) => a.length - b.length).slice(0, 10).join(' ')}`); continue }
    const i = get(hit)
    let body = i.body
    if (i.hFlip || i.rotate) body = `<g transform="${i.hFlip ? `translate(${box} 0) scale(-1 1)` : ''}${i.rotate ? `rotate(${i.rotate * 90} ${box / 2} ${box / 2})` : ''}">${body}</g>`
    out[look].draw[row[0]] = body.replace(/<path fill="none" d="[^"]*"\/>/g, '')
  }
}
if (lost.length) { console.log(lost.join('\n')); process.exitCode = 1 }
writeFileSync('src/look/icons.json', JSON.stringify(out))
console.log(Object.entries(out).map(([k, v]) => `${k} ${Object.keys(v.draw).length}`).join(', '), 'of', TABLE.length)
