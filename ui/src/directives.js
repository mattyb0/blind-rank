// App-wide custom directives, registered in main.js (and in UI tests).

/**
 * `v-countdown-bar="{ start, end, now, drain }"` fills (or, with `drain`, empties) an
 * element along x from `start` to `end` (ms, host clock). `now` is the host time at render.
 * The browser runs the animation on the compositor, so the bar moves smoothly without
 * Vue re-rendering anything. Pass `null` for a full, still bar.
 */
export const countdownBar = {
  mounted(el, { value }) {
    run(el, value)
  },
  updated(el, { value, oldValue }) {
    // Only restart when the countdown itself changes, not on every re-render.
    if (key(value) !== key(oldValue)) run(el, value)
  },
  unmounted(el) {
    el._countdown?.cancel()
  }
}

function key(v) {
  return v ? `${v.start}|${v.end}|${v.drain ? 1 : 0}` : 'full'
}

function run(el, v) {
  el._countdown?.cancel()
  el._countdown = null
  if (!v || !(v.end > v.start)) {
    el.style.transform = 'scaleX(1)'
    return
  }
  const span = v.end - v.start
  const done = Math.min(1, Math.max(0, (v.now - v.start) / span))
  const at = f => `scaleX(${v.drain ? 1 - f : f})`
  el.style.transform = at(1)
  const left = Math.max(0, v.end - v.now)
  if (!left || !el.animate) {
    el.style.transform = at(done)
    return
  }
  el._countdown = el.animate([{ transform: at(done) }, { transform: at(1) }], { duration: left, easing: 'linear', fill: 'forwards' })
  // Cancelling (a new countdown, or unmounting) rejects `finished`; that's expected.
  el._countdown.finished?.catch(() => {})
}

export default function install(app) {
  app.directive('countdown-bar', countdownBar)
}
