import { bar, desktop } from './examples.js'

function transfer(root) {
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) return
  const wire = root.querySelector('.example-wire')
  const vertical = wire.clientHeight > wire.clientWidth
  const dot = document.createElement('i')
  wire.replaceChildren(dot)
  const travel = vertical ? 'translateY(' + wire.clientHeight + 'px)' : 'translateX(' + wire.clientWidth + 'px)'
  dot.animate([{ transform: 'none' }, { transform: travel }], 480).onfinish = () => dot.remove()
  const target = root.querySelector('.example-pane:last-child .example-body')
  for (const animation of target.getAnimations()) animation.cancel()
  target.animate([{ opacity: .6 }, { opacity: 1 }], { delay: 400, duration: 250, fill: 'backwards' })
}

const widget = desktop('widget-demo', `
  ${bar()}
  <div class="example-wire" aria-hidden="true"></div>
  <div class="example-pane">
    <div class="sample-title">⠿ Runner</div>
    <div class="example-body"><strong>Auto-run on</strong><br>echo "Battery at $RATSPACE_PERCENT%"<br><b aria-live="polite"></b></div>
  </div>`)
widget.insertAdjacentHTML('beforeend', `<div class="sample-actions">
  <button>Connect battery</button><button disabled>Change charge</button>
</div>`)
const [battery, toggle, change] = widget.querySelectorAll('button')
const runner = widget.querySelector('.example-pane')
const log = runner.querySelector('b')
let percent = 72
function connect(on) {
  widget.classList.toggle('connected', on)
  toggle.textContent = on ? 'Disconnect' : 'Connect battery'
  change.disabled = !on
  log.textContent = on ? 'Waiting for a change…' : 'No input connected'
  if (on) transfer(widget)
}
connect(false)
toggle.onclick = () => connect(change.disabled)
battery.onclick = () => change.disabled ? connect(true) : change.click()
battery.draggable = true
battery.ondragstart = event => {
  event.dataTransfer.setData('text/plain', 'Battery')
  runner.classList.add('drop-target')
}
battery.ondragend = () => runner.classList.remove('drop-target')
runner.ondragover = event => {
  if (runner.classList.contains('drop-target')) event.preventDefault()
}
runner.ondrop = event => {
  if (!runner.classList.contains('drop-target')) return
  event.preventDefault()
  connect(true)
}
change.onclick = () => {
  percent = percent === 1 ? 100 : percent - 1
  battery.textContent = '▰ ' + percent + '%'
  transfer(widget)
  log.textContent = 'Battery at ' + percent + '%'
}
