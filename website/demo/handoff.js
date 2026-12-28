(() => {
  const section = document.querySelector('#remotes')
  const demo = section.querySelector('.handoff')
  const find = selector => demo.querySelector(selector)
  const caption = section.querySelector('figcaption span')
  const toggle = section.querySelector('figcaption button')
  const reduced = matchMedia('(prefers-reduced-motion: reduce)')
  const scenes = [
    [0, 'desk', 'Start the tests in a remote session.'],
    [2600, 'away', 'Detach. The tests keep running on the server.'],
    [5000, 'login', 'Connect to the same session from your laptop.'],
    [8100, 'attached', 'Your browser and terminal are right where you left them.'],
    [11200, 'pick', 'Back on your local desktop, select just the test pane.'],
    [13900, 'import', 'Watch the remote tests finish beside your local editor.']
  ]
  const command = 'ratspace attach server:work'
  const finish = 15900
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
      const device = find('.device')
      device.classList.toggle('laptop', laptop)
      if (scene === 'login' && !reduced.matches) {
        device.animate([
          { transform: 'translateY(12%)', opacity: 0 },
          { transform: 'none', opacity: 1 }
        ], { duration: 460, easing: 'ease-out' })
      }
      find('.machine').textContent = laptop ? 'Laptop' : 'Desktop'
      find('.tests .strip span').textContent = scene === 'import' ? 'server · npm test' : 'npm test'
    }
    if (scene === 'login') {
      find('.login span').textContent = command.slice(0, Math.max(0, (elapsed - start - 450) / 65))
    }
    // Both views follow one server clock, even while the viewer is detached.
    const count = 2 + Math.floor(46 * elapsed / finish)
    const progress = count + '/48 tests'
    if (find('.count').textContent === progress) return
    demo.style.setProperty('--progress', count / 48)
    find('.count').textContent = progress
    find('.result').textContent = count === 48 ? '✓ 48 passed' : progress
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
