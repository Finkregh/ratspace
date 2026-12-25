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

const capture = pair('window-capture', 'Linked windows', 'Window Capture', `
  <select aria-label="Window to capture"><option>Firefox · Moon tour</option><option>Terminal · Tests</option></select>
  <div class="sample-window"></div>
  <button type="button" class="primary">Capture PNG</button>`)

const prompt = pair('prompt-builder', 'Prompt Builder', 'Review', `
  <textarea rows="2" maxlength="400" aria-label="Prompt">Make the booking button wider.</textarea>
  <label><input type="checkbox" checked> tour.css</label>
  <label><input type="checkbox" checked> <span class="image-name"></span></label>
  <label><input type="checkbox"> Test output</label>
  <button class="primary" type="button">Paste into Codex</button>`)
const draft = prompt.find('textarea')
const paste = prompt.find('button')
const context = prompt.demo.querySelectorAll('input')
let screenshot
function review() {
  const parts = [draft.value.trim()]
  if (context[0].checked) parts.push('File: /orbit/tour.css\n.book { width: 60px; }')
  if (context[1].checked) parts.push('Screenshot: /captures/' + screenshot)
  if (context[2].checked) parts.push('Terminal pane-2:\nFAIL · Button too narrow')
  prompt.output.textContent = parts.join('\n\n')
  prompt.output.previousElementSibling.textContent = 'Review'
  paste.textContent = 'Paste into Codex'
  paste.disabled = !draft.value.trim()
}
prompt.demo.oninput = review
paste.onclick = () => {
  prompt.output.previousElementSibling.textContent = 'Codex · Unsent draft'
  paste.textContent = '✓ Pasted'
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
  prompt.find('.image-name').textContent = screenshot
  review()
}
windowChoice.onchange = showWindow
capture.find('button').onclick = () => {
  snap()
  capture.pulse()
}
showWindow()
snap()

const activity = pair('activity', 'Activity · Codex', 'Terminal · orbit', `
  <strong>Run the UI tests?</strong>
  <span>npm test</span>
  <div class="actions"><button type="button" class="primary">Approve</button>
    <button type="button">Deny</button></div>
  <button type="button" hidden>New request</button>`)
const [approve, deny, retry] = activity.demo.querySelectorAll('button')
function decide(accepted) {
  const waiting = accepted === undefined
  activity.find('.actions').hidden = !waiting
  retry.hidden = waiting
  activity.find('strong').textContent = waiting ? 'Run the UI tests?' : accepted ? 'Approved' : 'Denied'
  activity.output.innerHTML = waiting ? '✓ Edited tour.css<br><strong>Waiting for approval</strong>'
    : accepted ? '$ npm test<br><span class="plus">✓ 12 tests passed</span>' : 'Request denied<br>Tests skipped'
}
approve.onclick = () => decide(true)
deny.onclick = () => decide(false)
retry.onclick = () => decide()
activity.demo.addEventListener('click', event => {
  if (event.target.tagName !== 'BUTTON') return
  activity.pulse()
  const next = retry.hidden ? approve : retry
  next.focus({ preventScroll: true })
})
decide()

choices('diff', 'Changed files', 'Diff · HEAD', [
  ['tour.css <small>+1 −1</small>', '.book {<br><del>−  width: 60px;</del><ins>+  width: auto;</ins>}'],
  ['tour.html <small>+1 −1</small>', '&lt;button&gt;<del>−  Book</del><ins>+  Book a seat</ins>&lt;/button&gt;'],
  ['tour.test.js <small>+2</small>', '<ins>+ const btn = getButton()</ins><ins>+ expect(btn).toFit()</ins>']
])

choices('explorer', 'Explorer · ~/orbit', 'Preview', [
  ['README.md', '<strong>Moon tour</strong>Book a flight to the moon.<br>✓ 12 tests passed'],
  ['src/tour.css', '<strong>.book {</strong>  width: auto;<br>  padding: 8px;<br>}'],
  ['package.json', '{<br>  <span class="plus">"name"</span>: "orbit",<br>  <span class="plus">"version"</span>: "1.2.0"<br>}']
])

const preview = pair('preview', 'README.md', 'Preview · Markdown', `
  <textarea rows="4" aria-label="Edit sample Markdown" maxlength="400"># Release checklist
- [x] Fix button
- [x] Run tests
- [ ] Ship</textarea>`)
function renderNotes() {
  const lines = preview.find('textarea').value.split('\n')
  preview.output.replaceChildren(...lines.map(line => {
    const row = document.createElement(line.startsWith('# ') ? 'strong' : 'div')
    row.textContent = line.replace(/^# /, '').replace(/^- \[x\] /i, '✓ ').replace(/^- \[ \] /, '□ ')
    return row
  }))
}
preview.demo.oninput = () => {
  renderNotes()
  preview.pulse()
}
renderNotes()

choices('artifacts', 'Artifacts · Recent files', 'Preview', [
  ['report.json <small>64 B</small>', '{<br>  "tests": 12,<br>  "failed": <span class="plus">0</span><br>}'],
  ['notes.md <small>126 B</small>', '<strong>Release notes</strong>The booking button now fits long labels.'],
  ['build.log <small>2 KB</small>', 'Building orbit…<br>dist/app.js  22 KB<br><span class="plus">✓ Done in 218 ms</span>']
])

choices('worktrees', 'Worktrees', 'Terminal', [
  ['main', '<strong>~/orbit</strong>$ git branch --show-current<br>main'],
  ['fix/button', '<strong>~/orbit-fix</strong>$ git branch --show-current<br>fix/button'],
  ['docs', '<strong>~/orbit-docs</strong>$ git branch --show-current<br>docs']
])

choices('processes-and-ports', 'Processes · npm run dev', 'Pane inspection', [
  ['Processes', '<strong>PID    Command     RSS</strong>8410   npm       48 MB<br>8422   node      92 MB'],
  ['Ports', '<strong>Port   Owner     State</strong>:5173  node      LISTEN<br><span class="plus">TCP · 127.0.0.1:5173</span>']
])

choices('costs', 'Costs · Scope', 'Usage estimate', [
  ['Linked pane', '<div class="usage"><i style="--share:100%"></i><div><strong>≈ $0.24</strong>Codex · 18k tokens</div></div>'],
  ['Workspace', '<div class="usage"><i style="--share:60%"></i><div><strong>≈ $0.40</strong>Codex · 18k<br><span class="plus">Claude Code · 12k</span></div></div>']
])

choices('sessions', 'Sessions', 'Desktop', [
  ['cheese-orbit <small>detached</small>', '<strong>cheese-orbit · attached</strong>~/orbit $ npm run dev<br><span class="plus">Ready on :5173</span>'],
  ['rat-nova <small>saved</small>', '<strong>rat-nova · restored</strong>~/docs $<br>Explorer · Preview']
])

const watcher = pair('watcher', 'Editor · orbit', 'Watcher · **/*.rs', `
  <button class="sample-row" type="button">Save src/lib.rs</button>
  <button class="sample-row" type="button">Save README.md</button>
  <button class="sample-row" type="button">Save target/build.rs</button>`)
const runner = pair('runner', 'Runner · cargo test', 'Activity', `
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
  runner.pulse()
}
runner.find('button').onclick = runTests
runTests()
watcher.output.innerHTML = '<strong>Watching /orbit</strong>Save a file to test the filter.'
watcher.demo.querySelectorAll('button').forEach((button, index) => {
  button.onclick = () => {
    if (index) {
      watcher.output.textContent = index === 1 ? 'Skipped · file does not match **/*.rs' : 'Skipped · target/ is in .gitignore'
      return
    }
    watcher.output.innerHTML = '<strong>changed</strong>["/orbit/src/lib.rs"]'
    if (runner.find('input').checked) {
      runTests()
      const link = document.createElement('a')
      link.href = '#runner'
      link.textContent = 'View test result ↓'
      watcher.output.append(link)
    }
    watcher.pulse()
  }
})
