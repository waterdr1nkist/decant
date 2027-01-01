import { local } from '../lang/index.svelte'
import { invoke } from '@tauri-apps/api/core'
import type { Raw } from '../look/pack'

export type Kind = 'image' | 'audio' | 'video' | 'sheet' | 'subtitle' | 'document' | 'slides' | 'pdf'
export type FileInfo = { path: string; name: string; size: number; kind: Kind | null; targets: string[]; problem: string | null }
export type Work =
  | { kind: 'convert'; src: string; target: string; quality: number; model: string; /** Videos can be made larger on the way. */ enlarge?: Enlarge | null; /** The language that words are translated into, as a short code. */ to?: string }
  | { kind: 'compress'; src: string; options: { targetMb: number | null; quality: number; hevc: boolean; maxHeight: number | null; gpu: boolean } }
  | { kind: 'download'; options: { url: string; audio: string | null; maxHeight: number | null; subtitles: boolean; /** From and to. null is the end of the video. */ part: [number, number | null] | null } }
  | { kind: 'album'; srcs: string[] }
  | { kind: 'clip'; cut: { src: string; start: number; end: number; /** The audio tracks that stay. null keeps them all. */ tracks: number[] | null; gpu: boolean; fast: boolean; /** In slow motion. */ slow?: { speed: number; how: How } | null }; fit: Extract<Work, { kind: 'compress' }>['options'] | null }
  | { kind: 'edit'; fit: Extract<Work, { kind: 'compress' }>['options'] | null; edit: { from: string;
      clips: { src: string; start: number; end: number; crop: Area | null; speed: number; smooth: boolean }[]
      rows: { duck: boolean; pieces: { src: string; track: number; start: number; end: number; at: number; gain: number; speed: number }[] }[]
      style: { look: string; place: string; size: number; colour: string | null }; lut: string | null; double: How | null; enlarge: Enlarge | null
      length: number; fadeIn: number; fadeOut: number; even: boolean; captions: Word[][]; target: string; name: string; gpu: boolean; fast: boolean } }
  | { kind: 'photo'; src: string; edit: PhotoEdit }
  | { kind: 'clean'; src: string }
  | { kind: 'recipe'; src: string; name: string; steps: Step[] }
  | { kind: 'update' }
/** Done by an add-on, or the basic way. */
export type How = 'ai' | 'basic'
export type Enlarge = { times: 2 | 4; how: How }
/** One step of a recipe, with everything it needs. */
export type Step = { do: 'convert'; target: string; quality: number; model: string } | { do: 'compress'; options: Extract<Work, { kind: 'compress' }>['options'] } | { do: 'clean' }
/** What new files take over from the old ones. Jobs made before this was kept with them go by the settings. */
export type Keep = { photoInfo?: 'all' | 'noPlace' | 'none'; keepDates?: boolean }
export type Mark = { text: string; place: string; size: number; strength: number }
/** How closely a photo's subject is cut out. The closer one is an add-on of its own. */
export type Cut = 'standard' | 'high'
export type PhotoEdit = { flip: boolean; turn: number; crop: Area | null; longest: number | null; /** Larger than it is, instead of `longest`. */ enlarge: Enlarge | null; mark: Mark | null; back: string | null; detail: Cut; target: string; quality: number
  /** In steps of a camera, and two from -100 to 100. */
  exposure: number; brightness: number; contrast: number; hide: Stroke[] }
/** One go with the privacy brush. Places are fractions of the photo as it came, and `size` of its shorter side. */
export type Stroke = { points: [number, number][]; size: number; pixels: boolean; /** Takes away what's under it instead of hiding it. */ erase?: How }
/** Something a file says about you. */
export type Detail = { name: string; value: string }
export type Rule = { pattern: string; find: string; replace: string; case: '' | 'lower' | 'upper' | 'title'; start: number; digits: number; lowerExt: boolean }
export type NewName = { from: string; to: string; problem: string | null }
export type Source = { kind: 'screen'; id: string } | { kind: 'window'; id: number }
export type Sources = { screens: { id: string; name: string; w: number; h: number; main: boolean }[]; windows: { id: number; title: string; app: string; away: boolean }[]; mics: [string, string][]; border: boolean; /** Programs that can be heard, by file name. */ apps: [string, string][] }
export type Capture = { source: Source; area: Area | null; fps: number; maxHeight: number; quality: number; hevc: boolean; cursor: boolean; sound: boolean; gameOnly: boolean; mic: boolean; micDevice: string; micVolume: number; separate: boolean; /** Only what this program plays, by its file name. */ app: string; /** Marks moments that are suddenly loud. */ autoMark: boolean }
/** A moment in a clip, in seconds. `auto` ones were only loud. */
export type Marker = { at: number; auto?: boolean }
export type Hearing = Pick<Capture, 'sound' | 'gameOnly' | 'app' | 'mic' | 'micDevice'>
/** In decibels: 0 is as loud as it gets, and -100 is silence. null can't be heard at all. */
export type Levels = { sound: number | null; mic: number | null }
/** The game that's open, and what instant replay holds. */
export type Status = { game: string | null; kept: { seconds: number; bytes: number; disk: boolean } | null }
/** Seconds recorded so far, and how many seconds a clip holds. null is off. */
export type Recorder = { recording: number | null; paused: boolean; clips: number | null }
export type JobUpdate =
  | { state: 'running'; id: string; progress: number | null; text: string }
  | { state: 'done'; id: string; outputs: string[]; note: string; before: number | null; after: number | null }
  | { state: 'failed'; id: string; message: string }
  | { state: 'cancelled'; id: string }
export type Entry = { url: string; title: string; duration: number | null; thumbnail: string | null }
export type Found = { title: string; channel: string; playlist: boolean; heights: number[]; entries: Entry[] }
export type About = { version: string; downloads: string | null; inputs: string[]; videos: string[]; shrinkable: string[]; photos: string[]; sounds: string[]; cleanable: string[]; fonts: string[] }

export type Area = { x: number; y: number; w: number; h: number }
export type Style = { font: string; size: number; color: string; bold: boolean; italic: boolean }
export type Item =
  | { type: 'text'; ids: number[]; area: Area; text: string; style: Style }
  | { type: 'image' | 'shape'; ids: number[]; area: Area }
  /** Text read from a scan. It can be copied, not changed. */
  | { type: 'scan'; area: Area; text: string }
  | { type: 'field'; id: number; area: Area; value: string }
  | { type: 'check'; id: number; area: Area; checked: boolean; radio: boolean }
  | { type: 'choice'; id: number; area: Area; value: string; options: string[] }
export type Doc = { path: string; name: string; pages: { key: number; w: number; h: number }[]; canUndo: boolean; canRedo: boolean; dirty: boolean; locked: boolean; signed: boolean }
/** One place the searched text is, which can run over several lines. */
export type Hit = { page: number; areas: Area[] }
/** A video in the recordings folder. `title` is what's before the date in its name, and `rest` what's after. */
export type ClipFile = { path: string; title: string; rest: string; taken: string | null; changed: number; size: number; /** The moments in it that were marked. */ marks: Marker[] }
export type MediaInfo = { duration: number; width: number; height: number; fps: number; video: string; audio: string; /** What each audio track is called, if it has a name. */ tracks: string[] }
/** Something that's said, in seconds. */
export type Word = { from: number; to: number; text: string }
export type SpeechModel = { id: 'fast' | 'accurate'; mb: number; ready: boolean }
/** See addons.rs. `size` is the download, `bytes` what it takes up, `partial` what there is of a download that was cut off. */
export type Addon = {
  id: string; name: string; summary: string; category: 'audio' | 'video' | 'photo' | 'pdf' | 'workflow' | 'looks'; installed: boolean; damaged: boolean; bytes: number; size: number; partial: number; version: number
  deps: string[]; /** Installed ones that need it. */ dependents: string[]; used_by: string[]; license: string; license_url: string; prefers_gpu: boolean; /** Only there for others. */ shared: boolean; legacy_path: string | null
}
/** The add-ons folder. `own` is one somebody picked, and `missing` is when it isn't there. */
export type AddonPlace = { dir: string; own: boolean; missing: boolean; free: number | null }
/** `checked` is when it last looked for a newer one. `safe` is whether it's at least `oldest`. */
export type Downloader = { version: string; checked: number | null; oldest: string; safe: boolean }
export type Edit = { op: string; [k: string]: unknown }

/** The page from a distance, painted on the window the moment it opens. The panel is the one the tools sit on. */
export type Face = { back: number[]; panel: { x: number; y: number; w: number; gap: number; round: number; colour: number[] } | null }

/** Files opened from outside, and the tool chosen for them if there was one. */
export type Opened = { tool: 'convert' | 'compress' | 'video' | 'pdf' | 'photo' | 'sound' | 'clean' | 'rename' | /** From the list on the taskbar. */ 'clips' | 'record' | 'saveClip' | 'recent' | null; paths: string[] }
/** What others need to know to send something here. There's no PIN if nobody is asked for one. */
export type LanStatus = { on: boolean; name: string; pin: string | null; addresses: string[] }
/** Something nearby that can receive. `id` is how it's recognised, so nothing else can pretend to be it. */
export type Device = { id: string; name: string; kind: string; model: string; ip: string; port: number }
/** Somebody wants to send files. `names` are only the first few of `count`. */
export type Ask = { id: string; from: string; kind: string; ip: string; names: string[]; count: number; size: number }
export type LanEvent =
  | ({ what: 'ask' } & Ask)
  | { what: 'gone'; id: string }
  | { what: 'going'; id: string; done: number; of: number }
  | { what: 'over'; id: string; from: string; files: string[]; missing: number; stopped: boolean }
  | { what: 'trouble'; text: string }
/** A large tool this copy came without. It's fetched the first time it's needed. */
export type Missing = { id: 'documents' | 'speech' | 'downloads'; mb: number }

export const api = {
  startJob: (id: string, work: Work & Keep, outDir: string | null) => invoke('start_job', { id, work, outDir }),
  cancelJob: (id: string) => invoke('cancel_job', { id }),
  keepFromOriginals: (notes: 'all' | 'noPlace' | 'none', dates: boolean) => invoke('keep_from_originals', { notes, dates }),
  inspect: (paths: string[]) => invoke<FileInfo[]>('inspect', { paths }),
  lookUp: (id: string, url: string, wholePlaylist: boolean) => invoke<Found>('look_up', { id, url, wholePlaylist }),
  about: () => invoke<About>('about'),
  /** Whether the graphics card can compress video. Trying it takes a moment the first time. */
  gpuReady: () => invoke<boolean>('gpu_ready'),
  downloaderState: () => invoke<Downloader>('downloader_state'),
  updateDownloader: () => invoke<string>('update_downloader'),
  reveal: (path: string) => invoke('reveal', { path }),
  takeOpened: () => invoke<Opened[]>('take_opened'),
  /** Whether this PC needs Decant to draw less. */
  slowPc: () => invoke<boolean>('slow_pc'),
  showWindow: () => invoke('show_window'),
  menuShown: () => invoke<boolean>('menu_shown'),
  showMenu: (on: boolean) => invoke('show_menu', { on }),
  probeMedia: (path: string) => invoke<MediaInfo>('probe_media', { path }),
  allowPreview: (path: string) => invoke('allow_preview', { path }),
  videoFrame: (path: string, at: number) => invoke<ArrayBuffer>('video_frame', { path, at }),
  /** `id` is what cancelJob stops, here and for the wave. */
  videoStrip: (id: string, path: string, seconds: number) => invoke<ArrayBuffer>('video_strip', { id, path, seconds }),
  addons: {
    list: () => invoke<Addon[]>('addons_list'),
    place: () => invoke<AddonPlace>('addons_place'),
    /** Installs it with what it needs, or repairs it. Progress comes as a job called "addon:" and the id, which cancelJob stops. */
    install: (id: string) => invoke('addon_install', { id }),
    /** `force` goes ahead even if others need it. Gives the shared ones that nothing needs any more. */
    remove: (id: string, force = false) => invoke<{ unused: string[] }>('addon_remove', { id, force }),
    verify: (id: string) => invoke<boolean>('addon_verify', { id }),
    /** null goes back to Decant's own folder. Progress comes as "addons-move". `left` is how many old files are still in use. */
    move: (newDir: string | null) => invoke<{ dir: string; left: number }>('addons_move_dir', { newDir }),
  },
  /** Style packs: see src/look/pack.ts, which reads what these give. */
  packs: {
    list: () => invoke<Raw[]>('packs_list'),
    /** What's in a file somebody chose. Nothing is kept yet. */
    peek: (path: string) => invoke<Raw>('pack_peek', { path }),
    /** One of Decant's own by its id, or a file. Gives its id. */
    install: (what: { id: string } | { path: string }) => invoke<string>('pack_install', what),
    remove: (id: string) => invoke('pack_remove', { id }),
    font: (id: string) => invoke<ArrayBuffer>('pack_font', { id }),
  },
  /** Tells of new files in any of these, as 'watched-file' events with the folder's id. */
  watchFolders: (places: { id: string; dir: string }[]) => invoke('watch_folders', { places }),
  /** What's wrong with doing these steps to a file, or null. */
  recipeTrouble: (src: string, steps: Step[]) => invoke<string | null>('recipe_trouble', { src, steps }),
  missingTools: () => invoke<Missing[]>('missing_tools'),
  sendToShown: () => invoke<boolean>('send_to_shown'),
  showSendTo: (on: boolean) => invoke('show_send_to', { on }),
  /** What the taskbar lists under "Recent", the newest first. */
  recentFiles: (paths: string[]) => invoke('recent_files', { paths }),
  watchClipboard: (on: boolean) => invoke('watch_clipboard', { on }),
  checkUpdate: () => invoke<{ version: string } | null>('check_update'),
  installUpdate: () => invoke('install_update'),
  /** Width and height, the right way up. */
  pictureSize: (path: string) => invoke<[number, number]>('picture_size', { path }),
  openPage: (path: string) => invoke('open_page', { path }),
  /** The hairline Windows draws round the window (null leaves it to Windows), and how the page looks while Windows is light and while it's dark. */
  dressWindow: (line: number[] | null, back: number[], faces: [Face, Face]) => invoke('dress_window', { line, back, faces }),
  /** Carries on out of sight, with an icon by the clock. */
  hideWindow: () => invoke('hide_window'),
  /** Where the page's maximise button is, in real pixels, so Windows can offer its snap layouts there. */
  coverMaximise: (area: number[] | null) => invoke('cover_maximise', { area }),
  thumbnail: (path: string) => invoke<ArrayBuffer>('thumbnail', { path }),
  /** The picture a website shows for a video. Only JPG, PNG and WebP, up to 2 MB. */
  remoteThumbnail: (url: string) => invoke<ArrayBuffer>('remote_thumbnail', { url }),
  openFile: (path: string) => invoke('open_file', { path }),
  /** `cut` leaves only the subject. null is the whole photo. */
  photoPreview: (id: string, path: string, cut: Cut | null) => invoke<ArrayBuffer>('photo_preview', { id, path, cut }),
  soundWave: (id: string, path: string, track: number, seconds: number) => invoke<ArrayBuffer>('sound_wave', { id, path, track, seconds }),
  /** The decibels that bring a stretch to the usual loudness. */
  soundLevel: (path: string, track: number, start: number, end: number) => invoke<number>('sound_level', { path, track, start, end }),
  /** These three can take a while. `id` is what progress is reported under, and what cancelJob stops. */
  soundTrack: (id: string, path: string, track: number) => invoke<string>('sound_track', { id, path, track }),
  splitVocals: (id: string, path: string, track: number, voice: boolean, learned: boolean) => invoke<string>('split_vocals', { id, path, track, voice, learned }),
  /** A track with a cleaner voice. `strength` goes from 0 to 100. */
  cleanVoice: (id: string, path: string, track: number, strength: number, learned: boolean) => invoke<string>('clean_voice', { id, path, track, strength, learned }),
  /** Where somebody speaks, in seconds into the file. */
  findSpeech: (id: string, path: string, track: number, learned: boolean) => invoke<{ from: number; to: number }[]>('find_speech', { id, path, track, learned }),
  /** Where the faces are in a photo, or the lines of text, as fractions of it as it came. */
  photoFind: (id: string, path: string, text: boolean) => invoke<Area[]>('photo_find', { id, path, text }),
  /** What the last stroke leaves of a photo that has all of them. */
  eraseLook: (id: string, path: string, strokes: Stroke[]) => invoke<ArrayBuffer>('erase_look', { id, path, strokes }),
  /** `language` is a short code such as "de", or "auto". `english` writes it down in English, whatever is spoken. */
  hearWords: (id: string, path: string, track: number, model: string, language: string, english = false) => invoke<Word[]>('hear_words', { id, path, track, model, language, english }),
  /** From English. Back come as many texts, in the same order. */
  translateLines: (id: string, lines: { start: number; end: number; text: string }[], to: string) => invoke<string[]>('translate_lines', { id, lines, to }),
  /** Reads a text aloud into a new sound file, in a voice of the add-on or one that Windows has. */
  narrate: (id: string, text: string, voice: string, speed: number) => invoke<string>('narrate_text', { id, text, voice, speed }),
  windowsVoices: () => invoke<{ id: string; name: string; language: string }[]>('windows_voices'),
  /** Reads text in pictures with the add-on rather than with Windows, once it's there. */
  readTextWith: (offline: boolean) => invoke('read_text_with', { offline }),
  /** Sending to devices nearby, and receiving from them. What happens comes as 'lan' events. */
  lan: {
    status: () => invoke<LanStatus>('lan_status'),
    /** Nothing listens until this turns it on. null is the Downloads folder. */
    receive: (on: boolean, pin: boolean, folder: string | null) => invoke<LanStatus>('lan_receive', { on, pin, folder }),
    answer: (id: string, yes: boolean) => invoke('lan_answer', { id, yes }),
    /** Stops files that are on their way here. */
    refuse: (id: string) => invoke('lan_refuse', { id }),
    /** Looks for devices until cancelJob stops it. Each comes as a 'lan-found' event with this id. */
    look: (id: string) => invoke('lan_look', { id }),
    /** Finds the one at an address somebody typed. */
    meet: (address: string) => invoke<Device>('lan_meet', { address }),
    send: (id: string, to: Device, files: string[], pin: string) => invoke<{ what: 'done'; files: number } | { what: 'pin'; wrong: boolean }>('lan_send', { id, to, files, pin }),
  },
  /** Says that an edit doesn't play these working copies any more. */
  letGo: (paths: string[]) => invoke('let_go', { paths }),
  /** What the editors' working copies take up, in bytes. */
  editsSize: () => invoke<number>('edits_size'),
  clearEdits: () => invoke<number>('clear_edits'),
  /** When a file last changed, and how large it is. null if it's gone. */
  fileStamp: (path: string) => invoke<[number, number] | null>('file_stamp', { path }),
  /** Whether there's a graphics card the AI add-ons can draw with. */
  graphicsReady: () => invoke<boolean>('graphics_ready'),
  /** A look for the colours, as 33 × 33 × 33 colours of three bytes. Red goes by quickest. */
  colourTable: (lut: string) => invoke<ArrayBuffer>('colour_table', { lut }),
  readRecipes: (path: string) => invoke<string>('read_recipes', { path }),
  /** Saves subtitles, recipes or a project. */
  writeText: (path: string, text: string) => invoke('write_text', { path, text }),
  readProject: (path: string) => invoke<string>('read_project', { path }),
  besideGames: (change: boolean | null = null) => invoke<[number, boolean]>('beside_games', { change }),
  hiddenDetails: (path: string) => invoke<Detail[]>('hidden_details', { path }),
  planNames: (files: string[], rule: Rule) => invoke<NewName[]>('plan_names', { files, rule }),
  renameFiles: (pairs: [string, string][]) => invoke('rename_files', { pairs }),
  /** Smallest, oldest or first in the alphabet comes first. */
  sortFiles: (files: string[], by: 'name' | 'date' | 'size') => invoke<string[]>('sort_files', { files, by }),
  filesIn: (paths: string[]) => invoke<string[]>('files_in', { paths }),
  stillThere: (paths: string[]) => invoke<boolean[]>('still_there', { paths }),
  /** The list of what Decant has made, as JSON. null if there's no file for it yet. */
  history: {
    read: () => invoke<string | null>('read_history'),
    write: (list: string) => invoke('write_history', { list }),
  },
  clips: {
    all: (dir: string | null) => invoke<ClipFile[]>('clip_library', { dir }),
    /** What kind of video it is, and a picture from the middle of it. */
    look: async (path: string) => {
      const b = await invoke<ArrayBuffer>('clip_look', { path }), n = new DataView(b).getUint32(0, true)
      return { info: JSON.parse(new TextDecoder().decode(new Uint8Array(b, 4, n))) as MediaInfo, picture: new Blob([new Uint8Array(b, 4 + n)], { type: 'image/jpeg' }) }
    },
    /** A PNG, or nothing. */
    icon: (game: string) => invoke<ArrayBuffer>('game_icon', { game }),
    recycle: (paths: string[]) => invoke('recycle', { paths }),
    markers: (path: string) => invoke<Marker[]>('clip_markers', { path }),
  },
  record: {
    sources: () => invoke<Sources>('record_sources'),
    /** The newest frame, when there is one. Ask again for the next. */
    preview: (want: { run: number; source: Source; cursor: boolean; w: number; h: number; fps: number }) => invoke<ArrayBuffer>('record_preview', { want }),
    /** Ends the capture for that run at once. */
    /** Starts saying how loud it is, as 'levels' events. null stops. */
    levels: (want: Hearing | null) => invoke('watch_levels', { want }),
    status: () => invoke<Status>('recorder_status'),
    gameRules: (allow: string[], ignore: string[]) => invoke('game_rules', { allow, ignore }),
    /** Shows a card that says a recording starts in a moment. */
    soon: () => invoke('recording_soon'),
    stopPreview: (run: number) => invoke('stop_preview', { run }),
    /** While a shortcut is being chosen, pressing one does nothing. */
    hold: (on: boolean) => invoke('hold_keys', { on }),
    now: () => invoke<Recorder>('recorder_now'),
    look: (save: string, record: string, mark: string, colour: number) => invoke('recorder_look', { save, record, mark, colour }),
    /** Marks this moment in the recording, or in the next clip. */
    mark: () => invoke('mark_moment'),
    start: (options: Capture, dir: string | null, hide: boolean) => invoke('start_recording', { options, dir, hide }),
    stop: () => invoke('stop_recording'),
    pause: (on: boolean) => invoke('pause_recording', { on }),
    /** Finishes recordings that were cut off by a crash, and returns them. */
    rescue: (dir: string | null) => invoke<string[]>('rescue_recordings', { dir }),
    /** null switches clips off. */
    clips: (plan: { options: Capture; seconds: number; onDisk: boolean; gamesOnly: boolean } | null, dir: string | null) => invoke('set_clips', { plan, dir }),
    saveClip: () => invoke('save_clip'),
    folder: (dir: string | null) => invoke<string>('recordings_folder', { dir }),
  },
  openFolder: (dir: string) => invoke('open_folder', { dir }),
  copyFiles: (paths: string[]) => invoke('copy_files', { paths }),
  /** Starts dragging these files out of the window, and comes back when they're let go of. */
  dragOut: (paths: string[]) => invoke<'taken' | 'home' | 'nowhere'>('drag_out', { paths }),
  copiedFiles: () => invoke<string[]>('copied_files'),
  pdf: {
    open: (path: string, password: string | null = null) => invoke<Doc>('pdf_open', { path, password }),
    close: () => invoke('pdf_close'),
    render: (page: number, width: number) => invoke<ArrayBuffer>('pdf_render', { page, width }),
    items: (page: number) => invoke<Item[]>('pdf_items', { page }),
    /** `pattern` finds everything of one kind instead: 'email', 'phone', 'card', 'id', or 'custom' for the text as a pattern of its own. */
    find: (text: string, pattern: string | null = null) => invoke<Hit[]>('pdf_find', { text, pattern }),
    edit: (edit: Edit) => invoke<Doc>('pdf_edit', { edit }),
    undo: () => invoke<Doc>('pdf_undo'),
    redo: () => invoke<Doc>('pdf_redo'),
    save: (path: string) => invoke<Doc>('pdf_save', { path }),
    lock: (password: string | null) => invoke<Doc>('pdf_lock', { password }),
    /** `cancelJob` with this id stops it, and leaves the PDF as it was. */
    readScans: (id: string) => invoke<Doc>('pdf_read_scans', { id }),
    extract: (pages: number[], path: string) => invoke('pdf_extract', { pages, path }),
    split: (dir: string) => invoke<string[]>('pdf_split', { dir }),
  },
}

export function size(n: number) {
  const units = ['B', 'KB', 'MB', 'GB']
  let i = 0
  while (n >= 1024 && i < 3) { n /= 1024; i++ }
  return `${i < 2 || n >= 100 ? Math.round(n) : local(n.toFixed(1))} ${units[i]}`
}
export function clock(s: number | null) {
  if (!s) return ''
  const t = Math.round(s), h = Math.floor(t / 3600), m = Math.floor(t / 60) % 60
  return `${h ? `${h}:${String(m).padStart(2, '0')}` : m}:${String(t % 60).padStart(2, '0')}`
}
/** Pictures come as width, height, then the file. */
export function picture(b: ArrayBuffer) {
  const n = new DataView(b)
  return { w: n.getUint32(0, true), h: n.getUint32(4, true), blob: new Blob([b.slice(8)]) }
}
/** What was erased: where it goes, as fractions of the photo, and the picture that goes there. None if the brush missed the photo. */
export function patchOf(b: ArrayBuffer) {
  const n = new DataView(b), [x, y, w, h] = [0, 4, 8, 12].map((i) => n.getFloat32(i, true))
  return { x, y, w, h, blob: b.byteLength > 16 ? new Blob([b.slice(16)]) : null }
}
export const fileName = (p: string) => p.split(/[\\/]/).pop() ?? p
export const folderOf = (p: string) => p.replace(/[\\/][^\\/]*$/, '')
export const folderName = (p: string) => p.replace(/[\\/]+$/, '').split(/[\\/]/).pop() || p
/** To a tenth of a second, for cutting: 1:02.5 */
export function precise(s: number) {
  const t = Math.round(s * 10), h = Math.floor(t / 36000), m = Math.floor(t / 600) % 60, r = (t % 600) / 10
  return `${h ? `${h}:${String(m).padStart(2, '0')}` : m}:${r.toFixed(1).padStart(4, '0')}`
}
/** Reads 75, 1:15 or 1:02:03.5 as seconds. */
export function parseTime(text: string): number | null {
  const parts = text.trim().replace(',', '.').split(':')
  if (parts.length > 3 || !parts.every((p) => /^\d+(\.\d+)?$/.test(p))) return null
  return parts.reduce((t, p) => t * 60 + Number(p), 0)
}
