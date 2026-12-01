// Small synthesized sound effects (Web Audio, no files). Kept quiet so they sit under the music.

const MASTER_GAIN = 0.5
const NOISE_SECONDS = 1

let ctx = null
let master = null
let noise = null
/** 0 (silent) to 1 (full), from the volume control. */
let volume = 1

export function setVolume(value) {
  volume = Math.min(1, Math.max(0, value))
  if (master) master.gain.value = MASTER_GAIN * volume
}

function audio() {
  if (!ctx) {
    const Ctx = window.AudioContext || window.webkitAudioContext
    if (!Ctx) return null
    ctx = new Ctx()
    master = ctx.createGain()
    master.gain.value = MASTER_GAIN * volume
    master.connect(ctx.destination)
  }
  if (ctx.state === 'suspended') ctx.resume()
  return ctx
}

/** One enveloped oscillator note. Times in seconds. */
function tone(ac, { freq, to = freq, at = 0, dur = 0.12, type = 'sine', gain = 0.08 }) {
  const t = ac.currentTime + at
  const osc = ac.createOscillator()
  const env = ac.createGain()
  osc.type = type
  osc.frequency.setValueAtTime(freq, t)
  if (to !== freq) osc.frequency.exponentialRampToValueAtTime(to, t + dur)
  env.gain.setValueAtTime(0, t)
  env.gain.linearRampToValueAtTime(gain, t + 0.008)
  env.gain.exponentialRampToValueAtTime(0.0001, t + dur)
  osc.connect(env).connect(master)
  osc.start(t)
  osc.stop(t + dur + 0.02)
}

/** A filtered noise sweep, for whooshes. */
function whoosh(ac, { at = 0, dur = 0.5, from = 400, to = 3000, gain = 0.05 }) {
  if (!noise) {
    noise = ac.createBuffer(1, ac.sampleRate * NOISE_SECONDS, ac.sampleRate)
    const data = noise.getChannelData(0)
    for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1
  }
  const t = ac.currentTime + at
  const src = ac.createBufferSource()
  const filter = ac.createBiquadFilter()
  const env = ac.createGain()
  src.buffer = noise
  filter.type = 'bandpass'
  filter.Q.value = 1.2
  filter.frequency.setValueAtTime(from, t)
  filter.frequency.exponentialRampToValueAtTime(to, t + dur)
  env.gain.setValueAtTime(0, t)
  env.gain.linearRampToValueAtTime(gain, t + dur * 0.4)
  env.gain.exponentialRampToValueAtTime(0.0001, t + dur)
  src.connect(filter).connect(env).connect(master)
  src.start(t)
  src.stop(t + dur + 0.05)
}

// Notes (Hz) for the little melodies.
const C5 = 523.25, E5 = 659.25, G5 = 783.99, C6 = 1046.5, E6 = 1318.5, G4 = 392

const SOUNDS = {
  select: ac => tone(ac, { freq: 880, dur: 0.05, type: 'triangle', gain: 0.035 }),
  lock: ac => {
    tone(ac, { freq: C5, dur: 0.09, type: 'triangle', gain: 0.07 })
    tone(ac, { freq: G5, at: 0.07, dur: 0.16, type: 'triangle', gain: 0.07 })
  },
  tick: ac => tone(ac, { freq: 1400, dur: 0.03, type: 'square', gain: 0.025 }),
  urgent: ac => tone(ac, { freq: 1800, dur: 0.05, type: 'square', gain: 0.04 }),
  timeup: ac => {
    tone(ac, { freq: G5, to: G4, dur: 0.35, type: 'sawtooth', gain: 0.04 })
  },
  join: ac => {
    tone(ac, { freq: E5, dur: 0.08, gain: 0.06 })
    tone(ac, { freq: C6, at: 0.08, dur: 0.14, gain: 0.06 })
  },
  start: ac => {
    ;[C5, E5, G5, C6].forEach((freq, i) => tone(ac, { freq, at: i * 0.07, dur: 0.18, type: 'triangle', gain: 0.06 }))
    whoosh(ac, { at: 0.05, dur: 0.6 })
  },
  song: ac => whoosh(ac, { dur: 0.45, from: 300, to: 2500, gain: 0.04 }),
  reveal: ac => {
    whoosh(ac, { dur: 0.9, from: 200, to: 5000, gain: 0.06 })
    ;[C5, E5, G5, C6, E6].forEach((freq, i) => tone(ac, { freq, at: 0.25 + i * 0.09, dur: 0.5, type: 'triangle', gain: 0.05 }))
  }
}

export function play(name) {
  if (volume <= 0) return
  const ac = audio()
  const sound = SOUNDS[name]
  if (!ac || !sound) return
  try { sound(ac) } catch { /* audio is a nice-to-have */ }
}
