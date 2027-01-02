// Every shortcut there is, for the list beside Settings and the one in it. Keys held together are joined by "+", and a space is "or".
import type { Tool } from './order'

export type Shortcut = [keys: string, what: string]
export type Group = { name: string; tools: Tool[]; keys: Shortcut[] }

export const ANYWHERE: Shortcut[] = [
  ['Ctrl+1–9 Ctrl+0', 'Switch tool'], ['Ctrl+Tab', 'Next tool'], ['Ctrl+Shift+Tab', 'Previous tool'], ['Ctrl+K', 'Search everything'],
  ['Alt+← Alt+→', 'Back or forward, like the mouse’s side buttons'],
  ['Ctrl+O', 'Choose files'], ['Ctrl+V', 'Paste files or a link'], ['Ctrl+,', 'Open settings'], ['F11', 'Full screen'],
]
const MARKS: Shortcut[] = [['I', 'Set start'], ['O', 'Set end']]
export const BY_TOOL: Group[] = [
  { name: 'Clips', tools: ['clips'], keys: [
    ['Space', 'Play or pause'], ['← →', 'Back or forward 1 second'], ['Shift+← Shift+→', 'Back or forward 5 seconds'], ['F', 'Full screen'], ['M', 'Mute'], ['E', 'Edit clip'], ...MARKS, [']', 'Jump to next marker'],
    ['PgUp PgDn', 'Previous or next clip'], ['Del', 'Delete clip'], ['Esc', 'Close clip'],
  ] },
  { name: 'Edit video and audio', tools: ['video', 'sound'], keys: [
    ['Space', 'Play or pause'], ['S', 'Split'], ['C', 'Cut tool'], ...MARKS, [']', 'Jump to next marker'], ['Del', 'Remove selection'], ['← →', 'Back or forward 1 frame'], ['Shift+← Shift+→', 'Back or forward 1 second'],
    ['Home End', 'Go to start or end'], ['Plus -', 'Zoom in or out'], ['Ctrl+Z', 'Undo'], ['Ctrl+Y', 'Redo'],
    ['Alt+← Alt+→', 'Move the selected clip'], ['Ctrl+S', 'Save project'], ['Ctrl+Shift+S', 'Save project as'],
  ] },
  { name: 'Edit photos', tools: ['photo'], keys: [
    ['Ctrl+Z', 'Undo'], ['Ctrl+Y', 'Redo'], ['Space', 'Compare with the original'], ['B', 'Privacy brush'], ['Plus -', 'Zoom in or out'], ['0', 'Fit to window'], ['Shift+← Shift+→', 'Resize the crop'],
  ] },
  { name: 'Edit PDF', tools: ['pdf'], keys: [
    ['Ctrl+S', 'Save'], ['Ctrl+Shift+S', 'Save a copy'], ['Ctrl+F', 'Find text'], ['Ctrl+P', 'Print'], ['Ctrl+Z', 'Undo'], ['Ctrl+Y', 'Redo'],
    ['Ctrl+Plus Ctrl+-', 'Zoom in or out'], ['Ctrl+0', 'Reset zoom'], ['Del', 'Remove selection'],
    ['V', 'Select and edit'], ['T', 'Add text'], ['H', 'Highlight'], ['D', 'Draw'], ['R', 'Rectangle'], ['O', 'Oval'], ['L', 'Line'], ['B', 'Redact'],
  ] },
]
/** What's printed on each key, for every way of pressing it. */
export const caps = (keys: string) => keys.split(' ').map((way) => way.split('+').map((k) => (k === 'Plus' ? '+' : k)))
