import '@fontsource-variable/familjen-grotesk/index.css'
import '@fontsource-variable/nunito/index.css'
import '@fontsource/jersey-15/index.css'
import '@fontsource-variable/literata/index.css'
import '@fontsource-variable/exo-2/index.css'
import '@fontsource-variable/pixelify-sans/index.css'
import './app.css'
import './look/looks.css'
import { mount } from 'svelte'
import App from './App.svelte'
import { speak } from './lang/index.svelte'
import { settings } from './lib/settings.svelte'

// The words first, so nothing is seen in English and then changes.
await speak(settings.language).catch(() => {})
mount(App, { target: document.getElementById('app')! })
