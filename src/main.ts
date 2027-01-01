import '@fontsource-variable/familjen-grotesk/index.css'
import './app.css'
import './look/looks.css'
import { mount } from 'svelte'
import App from './App.svelte'
import { speak } from './lang/index.svelte'
import { begin } from './lib/pages.svelte'
import { packs } from './lib/packs.svelte'
import { settings } from './lib/settings.svelte'
import { fonts } from './look/fonts'

// The words, the letters and the page first, so nothing is seen in English, in another font or empty and then changes.
await Promise.all([speak(settings.language).catch(() => {}), fonts(settings.look), begin().catch(() => {}), settings.pack && packs.refresh()])
mount(App, { target: document.getElementById('app')! })
