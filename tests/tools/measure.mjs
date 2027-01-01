// What a sound is like, in numbers. x: samples of one sound, played at gain 1.
import { loudness, RATE } from '../../src/look/voice.ts'

function power(x, size = 8192) { // power spectrum, by a plain radix-2 FFT
  const n = 2 ** Math.ceil(Math.log2(Math.max(x.length, size))), re = new Float64Array(n), im = new Float64Array(n); re.set(x)
  for (let i = 1, j = 0; i < n; i++) { let bit = n >> 1; for (; j & bit; bit >>= 1) j ^= bit; j ^= bit; if (i < j) [re[i], re[j]] = [re[j], re[i]] }
  for (let len = 2; len <= n; len *= 2) for (let i = 0; i < n; i += len) for (let k = 0; k < len / 2; k++) {
    const w = -2 * Math.PI * k / len, c = Math.cos(w), s = Math.sin(w), a = i + k, b = a + len / 2, r = re[b] * c - im[b] * s, q = re[b] * s + im[b] * c
    re[b] = re[a] - r; im[b] = im[a] - q; re[a] += r; im[a] += q
  }
  return Array.from({ length: n / 2 }, (_, i) => [i * RATE / n, re[i] ** 2 + im[i] ** 2]).filter(([f]) => f >= 60)
}
const total = p => p.reduce((t, [, e]) => t + e, 0)
const centre = p => p.reduce((t, [f, e]) => t + f * e, 0) / total(p)
const share = (p, lo, hi) => total(p.filter(([f]) => f >= lo && f < hi)) / total(p)
const hearing = ([f, e]) => { const q = f * f, r = 12194 ** 2 * q * q / ((q + 20.6 ** 2) * Math.sqrt((q + 107.7 ** 2) * (q + 737.9 ** 2)) * (q + 12194 ** 2)); return [f, e * (r * 1.2589) ** 2] } // A-weighting
const db = v => 20 * Math.log10(v + 1e-12)

export function measure(x) {
  const peak = x.reduce((m, v) => Math.max(m, Math.abs(v)), 0); let a = 0, b = x.length
  while (Math.abs(x[a]) < peak / 1000) a++; while (Math.abs(x[b - 1]) < peak / 1000) b-- // from -60 dB to -60 dB
  const s = x.slice(a, b), energy = s.reduce((t, v) => t + v * v, 0), p = power(s)
  const w = RATE * 0.002, env = [] // 2 ms RMS, every 0.5 ms
  for (let i = -w; i < s.length; i += w / 4) { let e = 0; for (let k = Math.max(0, i); k < i + w && k < s.length; k++) e += s[k] ** 2; env.push(Math.sqrt(e / w)) }
  const top = Math.max(...env), at = env.indexOf(top), until = drop => (env.findLastIndex(v => v >= top * 10 ** (-drop / 20)) - at) / 2
  let sum = 0, i35 = 0, i65 = 0; s.forEach((v, i) => { sum += v * v; if (sum < energy * 0.35) i35 = i; if (sum < energy * 0.65) i65 = i })
  return {
    loud: loudness(x), peak: db(peak), crest: db(peak / Math.sqrt(energy / s.length)), ms: s.length / RATE * 1000,
    attack: (env.findIndex(v => v >= top * 0.9) - env.findIndex(v => v >= top * 0.1)) / 2, fall: until(40), // ms to fall 40 dB
    centroid: centre(p), bright: centre(p.map(hearing)), harsh: share(p, 2000, 5000), low: share(p, 60, 200),
    rise: 12 * Math.log2(centre(power(s.slice(i65))) / centre(power(s.slice(0, i35)))), // semitones, end against start
    ends: Math.max(db(Math.abs(x[0])), db(Math.abs(x.at(-1)))),
  }
}
