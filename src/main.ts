import '@fontsource-variable/familjen-grotesk/index.css'
import '@fontsource-variable/nunito/index.css'
import '@fontsource/jersey-15/index.css'
import './app.css'
import './look/looks.css'
import { mount } from 'svelte'
import App from './App.svelte'

mount(App, { target: document.getElementById('app')! })
