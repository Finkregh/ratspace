// Local examples only. No desktop access or external requests.
const examples = document.querySelectorAll('.component-demo')
const picker = document.querySelector('#component-picker')
const jump = document.createElement('select')
jump.setAttribute('aria-label', 'Jump to a component')
jump.add(new Option('Jump to a component', ''))
for (const example of examples) {
  const title = document.getElementById(example.dataset.example)
  jump.add(new Option(title.textContent, title.id))
  example.setAttribute('role', 'group')
  example.setAttribute('aria-label', title.textContent + ' example')
}
jump.onchange = () => {
  if (!jump.value) return
  const heading = document.getElementById(jump.value)
  location.hash = heading.id
  heading.querySelector('a').focus({ preventScroll: true })
  jump.value = ''
}
picker.prepend(jump)

function pair(name, left, right, controls) {
  const demo = document.querySelector(`[data-example="${name}"]`)
  demo.innerHTML = `
    <svg class="sample-sky" viewBox="0 0 900 540" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
      <use href="../architecture/desktop.svg#skyline"/>
    </svg>
    <div class="sample-pane">
      <div class="sample-title">${left}</div>
      <div class="sample-body">${controls}</div>
    </div>
    <div class="sample-wire" aria-hidden="true"></div>
    <div class="sample-pane">
      <div class="sample-title">${right}</div>
      <div class="sample-body" aria-live="polite" aria-atomic="true"></div>
    </div>`
  const find = selector => demo.querySelector(selector)
  const output = find('.sample-pane:last-child .sample-body')
  const wire = find('.sample-wire')
  function pulse() {
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) return
    const vertical = wire.clientHeight > wire.clientWidth
    wire.getAnimations().forEach(animation => animation.cancel())
    wire.animate([
      { backgroundPosition: '0% 0%, center' },
      { backgroundPosition: vertical ? '0% 100%, center' : '100% 0%, center' }
    ], { duration: 390, easing: 'ease-in-out' })
  }
  return { demo, find, output, pulse }
}

// Choice labels and markup are fixed fixtures. User edits always use textContent.
function choices(name, left, right, rows) {
  const { demo, output, pulse } = pair(name, left, right, rows.map(([label]) =>
    `<button class="sample-row" type="button">${label}</button>`).join(''))
  const buttons = demo.querySelectorAll('button')
  function select(index) {
    buttons.forEach((button, i) => button.setAttribute('aria-pressed', i === index))
    output.innerHTML = rows[index][1]
  }
  buttons.forEach((button, i) => button.onclick = () => {
    select(i)
    pulse()
  })
  select(0)
}

const capture = pair('window-capture', 'Linked windows', 'Window Capture • ~/orbit', `
  <select aria-label="Window to capture"><option>Firefox · Moon tour</option><option>Terminal · Tests</option></select>
  <div class="sample-window"></div>
  <button type="button" class="primary">Capture PNG</button>`)

const prompt = pair('prompt-builder', 'Prompt Builder • ~/orbit', 'Review → Codex', `
  <textarea rows="3" maxlength="400" aria-label="Prompt">Fix the button in {{screenshot}} using {{file}}</textarea>
  <div class="actions"><button type="button" class="sample-row">{{errors}}</button>
    <button type="button" class="sample-row">{{diff}}</button></div>
  <label><input type="checkbox"> Ctrl+P · Auto-publish once</label>
  <button class="primary" type="button">Paste into Codex</button>`)
const draft = prompt.find('textarea')
const paste = prompt.find('.primary')
const submit = prompt.find('input')
let screenshot
function review() {
  const values = {
    file: '/orbit/tour.css\n.book { width: 60px; }',
    screenshot: '/captures/' + screenshot,
    errors: 'FAIL · Button too narrow',
    diff: '- width: 60px;\n+ width: auto;',
    latest: '11 passed, 1 failed', terminal: '$ npm test', text: 'Moon tour'
  }
  prompt.output.textContent = draft.value.replace(/{{(\w+)}}/g,
    (match, key) => Object.hasOwn(values, key) ? values[key] : match)
  prompt.output.previousElementSibling.textContent = 'Review → Codex'
  paste.textContent = submit.checked ? 'Paste + Enter' : 'Paste into Codex'
  paste.disabled = !draft.value.trim()
}
for (const token of prompt.demo.querySelectorAll('.sample-row')) {
  token.onclick = () => {
    draft.value += '\n' + token.textContent
    review()
  }
}
prompt.demo.oninput = review
paste.onclick = () => {
  prompt.output.previousElementSibling.textContent = submit.checked ? 'Codex • Sent' : 'Codex • Unsent draft'
  paste.textContent = submit.checked ? '✓ Sent' : '✓ Pasted'
  submit.checked = false
  paste.disabled = true
  prompt.pulse()
}

const source = capture.find('.sample-window')
const windowChoice = capture.find('select')
function showWindow() {
  source.innerHTML = windowChoice.selectedIndex
    ? '<div>$ npm test<br><span class="minus">✗ Button too narrow</span></div>'
    : '<div class="moon"><i></i><div>Moon tour<span>Book a seat</span></div></div>'
}
let sequence = 0
function snap() {
  const title = windowChoice.selectedIndex ? 'tests' : 'tour'
  screenshot = sequence ? `${title}-${sequence}.png` : `${title}.png`
  sequence++
  capture.output.replaceChildren(source.cloneNode(true))
  const path = document.createElement('strong')
  path.textContent = '/captures/' + screenshot
  const link = document.createElement('a')
  link.href = '#prompt-builder'
  link.textContent = 'View in Prompt Builder ↓'
  capture.output.append(path, link)
  review()
}
windowChoice.onchange = showWindow
capture.find('button').onclick = () => {
  snap()
  capture.pulse()
}
showWindow()
snap()

const notifications = pair('notifications', 'Notifications • ~/orbit', 'Terminal • ~/orbit', `
  <strong>Run the UI tests?</strong>
  <span>npm test</span>
  <div class="actions"><button type="button" class="primary">Approve</button>
    <button type="button">Deny</button></div>
  <button type="button" hidden>New request</button>`)
const [approve, deny, retry] = notifications.demo.querySelectorAll('button')
function decide(accepted) {
  const waiting = accepted === undefined
  notifications.find('.actions').hidden = !waiting
  retry.hidden = waiting
  notifications.find('strong').textContent = waiting ? 'Run the UI tests?' : accepted ? 'Approved' : 'Denied'
  notifications.output.innerHTML = waiting ? '✓ Edited tour.css<br><strong>Waiting for approval</strong>'
    : accepted ? '$ npm test<br><span class="plus">✓ 12 tests passed</span>' : 'Request denied<br>Tests skipped'
}
approve.onclick = () => decide(true)
deny.onclick = () => decide(false)
retry.onclick = () => decide()
notifications.demo.addEventListener('click', event => {
  if (event.target.tagName !== 'BUTTON') return
  notifications.pulse()
  const next = retry.hidden ? approve : retry
  next.focus({ preventScroll: true })
})
decide()

choices('diff', 'Explorer • ~/orbit', 'Diff • ~/orbit', [
  ['tour.css <small>+1 −1</small>', '.book {<br><del>−  width: 60px;</del><ins>+  width: auto;</ins>}'],
  ['tour.html <small>+1 −1</small>', '&lt;button&gt;<del>−  Book</del><ins>+  Book a seat</ins>&lt;/button&gt;'],
  ['tour.test.js <small>+2</small>', '<ins>+ const btn = getButton()</ins><ins>+ expect(btn).toFit()</ins>']
])

const files = [
  ['README.md', 12, '<strong>Moon tour</strong>Book a flight to the moon.<br>✓ 12 tests passed'],
  ['tour.css', 1, '<strong>.book {</strong>  width: auto;<br>  padding: 8px;<br>}'],
  ['package.json', 35, '{<br>  "name": "orbit",<br>  "version": "1.2.0"<br>}']
]
const browser = pair('explorer', 'Terminal • ~/orbit', 'Explorer • ~/orbit', `
  <span>$ git status --short</span><span class="plus"> M tour.css</span>
  <span>Choose a file in Explorer.</span>`)
let recent = false, times = true
function tree() {
  browser.output.replaceChildren()
  function action(label, click) {
    const button = document.createElement('button')
    button.className = 'sample-row'
    button.textContent = label
    button.onclick = click
    browser.output.append(button)
  }
  for (const [file, age, body] of [...files].sort((a,b) => recent ? a[1]-b[1] : a[0].localeCompare(b[0]))) {
    action(file + (times ? '   ' + age + 'm ago' : ''), () => {
      browser.output.replaceChildren()
      action('‹ ' + file, tree)
      const text = document.createElement('div')
      text.innerHTML = body
      browser.output.append(text)
      browser.pulse()
    })
  }
  action(recent ? 's  Sort by name' : 's  Newest first', () => { recent = !recent; tree() })
  action(times ? 'm  Hide times' : 'm  Show times', () => { times = !times; tree() })
}
tree()

choices('worktrees', 'Worktrees • ~/orbit', 'Terminal', [
  ['main', '<strong>~/orbit</strong>$ git branch --show-current<br>main'],
  ['fix/button', '<strong>~/orbit-fix</strong>$ git branch --show-current<br>fix/button'],
  ['docs', '<strong>~/orbit-docs</strong>$ git branch --show-current<br>docs']
])

choices('processes-and-ports', 'Processes • ~/orbit', 'Pane inspection', [
  ['Processes', '<strong>PID    Command     RSS</strong>8410   npm       48 MB<br>8422   node      92 MB'],
  ['Ports', '<strong>Port   Owner     State</strong>:5173  node      LISTEN<br><span class="plus">TCP · 127.0.0.1:5173</span>']
])

choices('costs', 'Costs • ~/orbit', 'cheese-orbit · Estimate', [
  ['Linked pane', '<div class="usage"><i style="--share:100%"></i><div><strong>≈ $0.24</strong>Codex · 18k tokens</div></div>'],
  ['Workspace', '<div class="usage"><i style="--share:60%"></i><div><strong>≈ $0.40</strong>Codex · 18k<br><span class="plus">Claude Code · 12k</span></div></div>']
])

choices('sessions', 'Sessions', 'Desktop', [
  ['cheese-orbit <small>detached</small>', '<strong>cheese-orbit · attached</strong>~/orbit $ npm run dev<br><span class="plus">Ready on :5173</span>'],
  ['rat-nova <small>saved</small>', '<strong>rat-nova · restored</strong>~/docs $<br>Explorer • ~/docs']
])

const watcher = pair('watcher', 'Editor · orbit', 'Watcher • ~/orbit', `
  <label>Glob <input class="glob" value="**/*.rs" maxlength="80"></label>
  <button class="sample-row" type="button">Save src/lib.rs</button>
  <button class="sample-row" type="button">Save README.md</button>
  <button class="sample-row" type="button">Save target/build.rs</button>`)
const runner = pair('runner', 'Runner • ~/orbit', 'Notifications • ~/orbit', `
  <select aria-label="Preset"><option>cargo test</option><option>npm test</option><option>go test ./...</option></select>
  <label><input type="checkbox" checked> Auto-run on save</label>
  <button class="primary" type="button">Run tests</button>
  <span>Last run · exit 1</span>`)
let runCount = 0
function runTests() {
  const success = runCount++ % 2 === 1
  runner.find('.sample-body span').textContent = success ? 'Exit 0 · 0.28s' : 'Exit 1 · 0.31s'
  runner.output.innerHTML = success
    ? '<strong>Runner · cargo test</strong><span class="plus">✓ 12 tests passed</span>'
    : '<strong>Runner · cargo test</strong><span class="minus">✗ Session did not expire</span>'
  runner.output.querySelector('strong').textContent = 'Runner · ' + runner.find('select').value
  runner.pulse()
}
runner.find('button').onclick = runTests
runTests()
const glob = watcher.find('.glob')
const saves = [...watcher.demo.querySelectorAll('button')]
function matches(path) {
  if (path.startsWith('target/')) return false
  const words = glob.value.trim().split(/\s+/).filter(Boolean)
  const match = pattern => {
    // Match the sample's tiny set of paths without building a regex from user input.
    const cache = new Map()
    function test(i, j) {
      const key = i + ':' + j
      if (cache.has(key)) return cache.get(key)
      if (i === pattern.length) return j === path.length
      const deep = pattern.startsWith('**/', i)
      const more = j < path.length
      const result = deep ? test(i+3,j) || (more && test(i,j+1))
        : pattern[i] === '*' ? test(i+1,j) || (more && path[j] !== '/' && test(i,j+1))
        : more && (pattern[i] === path[j] || pattern[i] === '?' && path[j] !== '/') && test(i+1,j+1)
      cache.set(key, result)
      return result
    }
    return test(0,0)
  }
  const include = words.filter(word => !word.startsWith('!'))
  return (!include.length || include.some(match)) && !words.some(word => word.startsWith('!') && match(word.slice(1)))
}
glob.oninput = () => {
  const files = saves.map(button => button.textContent.slice(5)).filter(matches)
  watcher.output.textContent = files.length + (files.length === 1 ? ' match' : ' matches') + '\n' + files.join('\n')
}
glob.oninput()
for (const button of saves) {
  button.onclick = () => {
    const file = button.textContent.slice(5)
    if (!matches(file)) {
      watcher.output.textContent = 'Skipped · ' + file + (file.startsWith('target/') ? ' is ignored by Git' : ' does not match')
      return
    }
    watcher.output.textContent = 'Watching · 1 changed\n' + file
    if (runner.find('input').checked) {
      runTests()
      const link = document.createElement('a')
      link.href = '#runner'
      link.textContent = 'View test result ↓'
      watcher.output.append(link)
    }
    watcher.pulse()
  }
}
