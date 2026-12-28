(() => {
  const section = document.querySelector('#remotes')
  const demo = section.querySelector('.handoff')
  const find = selector => demo.querySelector(selector)
  const caption = section.querySelector('figcaption span')
  const toggle = section.querySelector('figcaption button')
  const reduced = matchMedia('(prefers-reduced-motion: reduce)')
  // Two viewers can follow the same running terminal.
  const desktop = find('.device').cloneNode(true)
  desktop.classList.add('shared')
  desktop.querySelector('.pair').replaceChildren(desktop.querySelector('.tests'))
  desktop.querySelectorAll('.login, .disconnected, .hosts').forEach(node => node.remove())
  demo.append(desktop)
  const scenes = [
    [0, 'desk', 'Run your desktop on a server.'],
    [2400, 'away', 'Detach without stopping your apps.'],
    [4500, 'login', 'Reconnect from another device.'],
    [7400, 'attached', 'Pick up where you left off.'],
    [9500, 'shared', 'Use the same session on multiple devices.'],
    [11900, 'pick', 'Choose a pane from any remote session.'],
    [14200, 'import', 'Work with local and remote panes side by side in Space.'],
    [18200, 'mobile', 'Next up, connect from your phone.']
  ]
  const command = 'ratspace attach server:work'
  const finish = scenes.at(-1)[0]
  const testsDone = finish - 1200
  let elapsed = 0
  let visible = false
  let paused = false
  let timer

  function draw() {
    const [start, scene, text] = scenes.findLast(([at]) => elapsed >= at)
    const laptop = scene !== 'desk' && scene !== 'away'
    if (demo.dataset.scene !== scene) {
      demo.dataset.scene = scene
      caption.textContent = text
      find('.device').classList.toggle('laptop', laptop)
      demo.classList.toggle('in-space', scene === 'pick' || scene === 'import')
      find('.tests .strip span').textContent = scene === 'import' ? 'server · npm test' : 'npm test'
    }
    if (scene === 'login') {
      find('.login span').textContent = command.slice(0, Math.max(0, (elapsed - start - 300) / 65))
    }
    // Both views follow one server clock, even while the viewer is detached.
    const count = 2 + Math.floor(46 * Math.min(elapsed / testsDone, 1))
    const progress = count + '/48 tests'
    if (find('.count').textContent === progress) return
    demo.style.setProperty('--progress', count / 48)
    find('.count').textContent = progress
    for (const result of demo.querySelectorAll('.result')) {
      result.textContent = count === 48 ? '✓ 48 passed' : progress
    }
  }

  function schedule() {
    clearInterval(timer)
    const done = elapsed === finish
    const play = visible && !document.hidden && !paused && !done
    demo.classList.toggle('playing', play)
    toggle.textContent = done ? 'Replay demo' : paused ? 'Resume demo' : 'Pause demo'
    if (!play) return
    const started = performance.now() - elapsed
    timer = setInterval(() => {
      elapsed = Math.min(finish, performance.now() - started)
      draw()
      if (elapsed === finish) schedule()
    }, 100)
  }

  function reset() {
    elapsed = reduced.matches ? finish : 0
    paused = false
    toggle.hidden = reduced.matches
    draw()
    schedule()
  }

  toggle.onclick = () => {
    if (elapsed === finish) return reset()
    paused = !paused
    schedule()
  }
  reset()
  reduced.addEventListener('change', reset)
  document.addEventListener('visibilitychange', schedule)
  new IntersectionObserver(([entry]) => {
    visible = entry.intersectionRatio >= .35
    schedule()
  }, { threshold: .35 }).observe(demo)
})()
