const demo = document.querySelector('.demo')
const key = demo.querySelector('kbd')
const caption = demo.querySelector('.cue span')
const replay = demo.querySelector('button')
const steps = [
  ['open', 'Super + S', 'Start a snapshot in Space', 1600],
  ['draw', '', 'Select both pane centers', 1850],
  ['name', '', 'Name the snapshot', 2100],
  ['save', 'Enter', 'Save the workflow', 1650],
  ['move', '', 'Drag the top edge to move both panes', 2150],
  ['fit', '', 'Click the name to fit the group', 1850],
  ['pick', 'Super + C', 'Choose Snapshots and select “checks”', 2300],
  ['restore', 'Enter', 'Restore in a new tab', 1200],
  ['done', '', 'Same pattern and command. Auto-run is off.', 0]
]

let current, remaining, timer, started, visible = false
demo.style.setProperty('--duration', steps.reduce((sum, step) => sum + step[3], 0) + 'ms')

function show(index) {
  current = index
  const [step, shortcut, text, duration] = steps[index]
  demo.dataset.step = step
  demo.classList.toggle('saved', index >= 3)
  key.hidden = !shortcut
  key.textContent = shortcut
  caption.textContent = text
  remaining = duration
  schedule()
}

function schedule() {
  const running = visible && !document.hidden
  demo.toggleAttribute('data-paused', !running)
  if (timer) {
    clearTimeout(timer)
    timer = null
    remaining = Math.max(1, remaining - (performance.now() - started))
  }
  if (running && remaining) {
    started = performance.now()
    timer = setTimeout(() => {
      timer = null
      show(current + 1)
    }, remaining)
  }
}

replay.onclick = () => {
  clearTimeout(timer)
  timer = null
  for (const animation of demo.querySelector('.track').getAnimations({ subtree: true })) {
    animation.currentTime = 0
  }
  show(0)
}
document.addEventListener('visibilitychange', schedule)
new IntersectionObserver(([entry]) => {
  visible = entry.intersectionRatio >= .3
  schedule()
}, { threshold: .3 }).observe(demo)
show(0)
