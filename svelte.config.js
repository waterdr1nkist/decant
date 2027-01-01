import { vitePreprocess } from '@sveltejs/vite-plugin-svelte'
import { translate } from './src/lang/wrap.js'
export default { preprocess: [translate, vitePreprocess()] }
