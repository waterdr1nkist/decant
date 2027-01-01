<script lang="ts">
  // The picture in other colours, drawn over the video while it's being edited. The same table of colours goes into the finished video, so both look
  // alike: see src-tauri/src/grade.rs. The graphics card looks every pixel up in it, which costs next to nothing.
  import { onDestroy, onMount } from 'svelte'
  import { api } from '../lib/api'
  import { say } from '../lib/app.svelte'
  import type { Player } from './player.svelte'
  let { player, lut, still, now }: { player: Player; lut: string; /** A picture of the video, where the window can't play it. */ still: string; /** Changes when something else is to be seen. */ now: unknown } = $props()
  const SIDE = 33
  let el = $state<HTMLCanvasElement>()
  /** Nothing's shown until there are colours to show it in. */
  let ready = $state(false)
  let g: WebGL2RenderingContext | null = null
  let picture: HTMLImageElement | null = null
  let frame = 0, gone = false
  const VERTEX = `#version 300 es
    out vec2 at; void main() { vec2 p = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0; at = vec2(p.x, 1.0 - p.y); gl_Position = vec4(p * 2.0 - 1.0, 0, 1); }`
  const PIXEL = `#version 300 es
    precision highp float; precision highp sampler3D; in vec2 at; out vec4 colour; uniform sampler2D picture; uniform sampler3D table;
    void main() { vec4 c = texture(picture, at); colour = vec4(texture(table, (c.rgb * ${SIDE - 1}.0 + 0.5) / ${SIDE}.0).rgb, c.a); }`

  function build() {
    g = el!.getContext('webgl2', { alpha: false, antialias: false, preserveDrawingBuffer: false })
    if (!g) return
    const p = g.createProgram()
    for (const [kind, text] of [[g.VERTEX_SHADER, VERTEX], [g.FRAGMENT_SHADER, PIXEL]] as const) { const s = g.createShader(kind)!; g.shaderSource(s, text); g.compileShader(s); g.attachShader(p, s) }
    g.linkProgram(p)
    if (!g.getProgramParameter(p, g.LINK_STATUS)) { g = null; return }
    g.useProgram(p)
    g.uniform1i(g.getUniformLocation(p, 'table'), 1)
    g.pixelStorei(g.UNPACK_ALIGNMENT, 1)
    for (const [unit, kind] of [[g.TEXTURE0, g.TEXTURE_2D], [g.TEXTURE1, g.TEXTURE_3D]] as const) {
      g.activeTexture(unit)
      g.bindTexture(kind, g.createTexture())
      for (const side of [g.TEXTURE_WRAP_S, g.TEXTURE_WRAP_T, g.TEXTURE_WRAP_R]) if (side !== g.TEXTURE_WRAP_R || kind === g.TEXTURE_3D) g.texParameteri(kind, side, g.CLAMP_TO_EDGE)
      g.texParameteri(kind, g.TEXTURE_MIN_FILTER, g.LINEAR)
      g.texParameteri(kind, g.TEXTURE_MAG_FILTER, g.LINEAR)
    }
  }
  function draw() {
    const v = player.picture.live.el as HTMLVideoElement, from = still ? picture : v
    if (!g || !el || !ready || !from) return
    const [w, h] = from === v ? [v.videoWidth, v.videoHeight] : [picture!.naturalWidth, picture!.naturalHeight]
    if (!w || (from === v && v.readyState < 2)) return
    // No more pixels than there are on screen.
    const k = Math.min(1, (el.clientWidth * devicePixelRatio) / w || 1), [cw, ch] = [Math.round(w * k), Math.round(h * k)]
    if (el.width !== cw || el.height !== ch) { el.width = cw; el.height = ch; g.viewport(0, 0, cw, ch) }
    g.activeTexture(g.TEXTURE0)
    try { g.texImage2D(g.TEXTURE_2D, 0, g.RGBA, g.RGBA, g.UNSIGNED_BYTE, from) } catch { return }
    g.drawArrays(g.TRIANGLES, 0, 3)
  }
  const soon = () => { cancelAnimationFrame(frame); frame = requestAnimationFrame(draw) }
  onMount(() => {
    build()
    // A video says when it has a new picture, whether it plays or jumped somewhere.
    const all = player.picture.slots.map((s) => s.el as HTMLVideoElement), ids = new Map<HTMLVideoElement, number>()
    for (const v of all) { const next = () => { if (gone) return; if (v === player.picture.live.el) draw(); ids.set(v, v.requestVideoFrameCallback(next)) }; next() }
    return () => { gone = true; for (const [v, id] of ids) v.cancelVideoFrameCallback(id) }
  })
  onDestroy(() => { cancelAnimationFrame(frame); g?.getExtension('WEBGL_lose_context')?.loseContext() })
  $effect(() => {
    const want = lut
    api.colourTable(want).then((b) => {
      if (gone || want !== lut || !g) return
      g.activeTexture(g.TEXTURE1)
      g.texImage3D(g.TEXTURE_3D, 0, g.RGB8, SIDE, SIDE, SIDE, 0, g.RGB, g.UNSIGNED_BYTE, new Uint8Array(b))
      ready = true
      soon()
    }, (e) => { if (!gone && want === lut) { ready = false; say(String(e), true) } })
  })
  $effect(() => {
    if (!still) { picture = null; soon(); return }
    const i = new Image()
    i.src = still
    i.decode().then(() => { picture = i; soon() }, () => {})
  })
  $effect(() => { void now; if (ready) soon() })
</script>

<canvas class={{ ready }} bind:this={el}></canvas>

<style>
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: contain; visibility: hidden; pointer-events: none; } .ready { visibility: visible; }
</style>
