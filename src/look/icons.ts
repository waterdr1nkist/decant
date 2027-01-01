// Every icon in the app. Each draws itself in the style of whichever look is worn, so pages import from here, never from a family.
// Adding one: put it here and in the table in scripts/icons.mjs, then run that.
import type { Component } from 'svelte'
import { AppWindow as _AppWindow, ArrowDown as _ArrowDown, ArrowLeft as _ArrowLeft, ArrowRight as _ArrowRight, ArrowUp as _ArrowUp, ArrowUpCircle as _ArrowUpCircle, AudioLines as _AudioLines, Bold as _Bold, Check as _Check, ChevronDown as _ChevronDown, Circle as _Circle, Clapperboard as _Clapperboard, ClipboardPaste as _ClipboardPaste, Copy as _Copy, Crop as _Crop, Download as _Download, ExternalLink as _ExternalLink, EyeOff as _EyeOff, FilePlus2 as _FilePlus2, FileText as _FileText, FileX as _FileX, FlipVertical2 as _FlipVertical2, FolderOpen as _FolderOpen, FolderPlus as _FolderPlus, Highlighter as _Highlighter, History as _History, Image as _Image, ImagePlus as _ImagePlus, Images as _Images, Italic as _Italic, LoaderCircle as _LoaderCircle, Lock as _Lock, LockOpen as _LockOpen, Minimize2 as _Minimize2, Minus as _Minus, Monitor as _Monitor, MonitorDot as _MonitorDot, MousePointer2 as _MousePointer2, Pause as _Pause, Pencil as _Pencil, Play as _Play, Plus as _Plus, Printer as _Printer, Redo2 as _Redo2, RefreshCw as _RefreshCw, Repeat as _Repeat, RotateCcw as _RotateCcw, RotateCw as _RotateCw, Save as _Save, ScanFace as _ScanFace, Scissors as _Scissors, Search as _Search, Settings2 as _Settings2, ShieldCheck as _ShieldCheck, Signature as _Signature, Slash as _Slash, Smartphone as _Smartphone, Square as _Square, Star as _Star, TextCursorInput as _TextCursorInput, Trash2 as _Trash2, Type as _Type, Undo2 as _Undo2, X as _X, Captions as _Captions, MicVocal as _MicVocal, Music as _Music, SquareSplitHorizontal as _SquareSplitHorizontal, Volume2 as _Volume2, VolumeX as _VolumeX, ZoomIn as _ZoomIn, ZoomOut as _ZoomOut } from '@lucide/svelte'
import Icon from './Icon.svelte'

export type Props = { size?: number; color?: string; strokeWidth?: number; fill?: string; class?: string; style?: string; /** Only for previews: the look to draw it in. */ look?: string }
/** The icon, with its own name and Lucide's drawing slipped in among its props. */
function as(name: string, lucide: unknown) {
  const own: Record<PropertyKey, unknown> = { name, lucide }
  return ((at: never, props: object) => Icon(at, new Proxy(props, {
    get: (p, k) => (k in own ? own[k] : Reflect.get(p, k)),
    has: (p, k) => k in own || k in p,
    ownKeys: (p) => [...new Set([...Reflect.ownKeys(p), 'name', 'lucide'])],
    getOwnPropertyDescriptor: (p, k) => (k in own ? { value: own[k], enumerable: true, configurable: true } : Reflect.getOwnPropertyDescriptor(p, k)),
  }) as never)) as unknown as Component<Props>
}
export const AppWindow = as('AppWindow', _AppWindow)
export const ArrowDown = as('ArrowDown', _ArrowDown)
export const ArrowLeft = as('ArrowLeft', _ArrowLeft)
export const ArrowRight = as('ArrowRight', _ArrowRight)
export const ArrowUp = as('ArrowUp', _ArrowUp)
export const ArrowUpCircle = as('ArrowUpCircle', _ArrowUpCircle)
export const AudioLines = as('AudioLines', _AudioLines)
export const Bold = as('Bold', _Bold)
export const Check = as('Check', _Check)
export const ChevronDown = as('ChevronDown', _ChevronDown)
export const Circle = as('Circle', _Circle)
export const Clapperboard = as('Clapperboard', _Clapperboard)
export const ClipboardPaste = as('ClipboardPaste', _ClipboardPaste)
export const Copy = as('Copy', _Copy)
export const Crop = as('Crop', _Crop)
export const Download = as('Download', _Download)
export const ExternalLink = as('ExternalLink', _ExternalLink)
export const EyeOff = as('EyeOff', _EyeOff)
export const FilePlus2 = as('FilePlus2', _FilePlus2)
export const FileText = as('FileText', _FileText)
export const FileX = as('FileX', _FileX)
export const FlipVertical2 = as('FlipVertical2', _FlipVertical2)
export const FolderOpen = as('FolderOpen', _FolderOpen)
export const FolderPlus = as('FolderPlus', _FolderPlus)
export const Highlighter = as('Highlighter', _Highlighter)
export const History = as('History', _History)
export const Image = as('Image', _Image)
export const ImagePlus = as('ImagePlus', _ImagePlus)
export const Images = as('Images', _Images)
export const Italic = as('Italic', _Italic)
export const LoaderCircle = as('LoaderCircle', _LoaderCircle)
export const Lock = as('Lock', _Lock)
export const LockOpen = as('LockOpen', _LockOpen)
export const Minimize2 = as('Minimize2', _Minimize2)
export const Minus = as('Minus', _Minus)
export const Monitor = as('Monitor', _Monitor)
export const MonitorDot = as('MonitorDot', _MonitorDot)
export const MousePointer2 = as('MousePointer2', _MousePointer2)
export const Pause = as('Pause', _Pause)
export const Pencil = as('Pencil', _Pencil)
export const Play = as('Play', _Play)
export const Plus = as('Plus', _Plus)
export const Printer = as('Printer', _Printer)
export const Redo2 = as('Redo2', _Redo2)
export const RefreshCw = as('RefreshCw', _RefreshCw)
export const Repeat = as('Repeat', _Repeat)
export const RotateCcw = as('RotateCcw', _RotateCcw)
export const RotateCw = as('RotateCw', _RotateCw)
export const Save = as('Save', _Save)
export const ScanFace = as('ScanFace', _ScanFace)
export const Scissors = as('Scissors', _Scissors)
export const Search = as('Search', _Search)
export const Settings2 = as('Settings2', _Settings2)
export const ShieldCheck = as('ShieldCheck', _ShieldCheck)
export const Signature = as('Signature', _Signature)
export const Slash = as('Slash', _Slash)
export const Smartphone = as('Smartphone', _Smartphone)
export const Square = as('Square', _Square)
export const Star = as('Star', _Star)
export const TextCursorInput = as('TextCursorInput', _TextCursorInput)
export const Trash2 = as('Trash2', _Trash2)
export const Type = as('Type', _Type)
export const Undo2 = as('Undo2', _Undo2)
export const X = as('X', _X)
export const Captions = as('Captions', _Captions)
export const MicVocal = as('MicVocal', _MicVocal)
export const Music = as('Music', _Music)
export const SquareSplitHorizontal = as('SquareSplitHorizontal', _SquareSplitHorizontal)
export const Volume2 = as('Volume2', _Volume2)
export const VolumeX = as('VolumeX', _VolumeX)
export const ZoomIn = as('ZoomIn', _ZoomIn)
export const ZoomOut = as('ZoomOut', _ZoomOut)
