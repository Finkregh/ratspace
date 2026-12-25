(() => {
  const section = document.querySelector('#components')
  const demo = section.querySelector('.workflow')
  const find = selector => demo.querySelector(selector)
  const toggle = section.querySelector('figcaption button')
  const caption = section.querySelector('figcaption span')
  const reduced = matchMedia('(prefers-reduced-motion: reduce)')
  const scenes = [
    ['Open Window Capture beside the browser.', 'picker', 1550],
    ['Connect it to the browser.', 'shot', 1150],
    ['Add the screenshot to a prompt.', 'builder', 1950],
    ['Paste the prompt into an agent terminal.', 'command', 1950],
    ['Try approving or denying the test run.', 'activity', 4700],
    ['Follow the test run in Activity.', 'command', 1650],
    ['Check the fix against the original capture.', 'patch', 3800],
    ['Tests skipped. Try a different decision.', 'activity', 3200]
  ]
  let step = 0
  let visible = false
  let paused = false
  let remaining = 0
  let deadline = 0
  let timer

  function pulse(name, reverse = false) {
    if (reduced.matches) return
    const wire = find(`.signals use[href="#${name}-wire"]`)
    wire.animate([
      { strokeDashoffset: reverse ? -1 : 0, opacity: 0 },
      { opacity: 1, offset: .1 },
      { opacity: 1, offset: .9 },
      { strokeDashoffset: reverse ? 0 : -1, opacity: 0 }
    ], { duration: 720, delay: 330 })
  }

  function show(index) {
    step = index
    const [description, active, duration] = scenes[index]
    caption.textContent = description
    remaining = duration
    clearTimeout(timer)
    timer = null
    const done = step === 6
    const denied = step === 7
    demo.classList.toggle('fixed', done)
    for (const pane of demo.querySelectorAll('.pane')) {
      pane.classList.toggle('active', pane.classList.contains(active))
    }
    const reveal = (selector, from) => {
      const element = find(selector)
      element.classList.toggle('pending', index < from)
      element.inert = index < from
    }
    find('.picker').hidden = step !== 0
    reveal('.shot', 1)
    reveal('#capture-wire', 1)
    reveal('.builder', 2)
    reveal('#image-wire', 2)
    reveal('#prompt-wire', 2)
    reveal('#activity-wire', 4)
    reveal('.activity', 4)
    reveal('#diff-wire', 4)
    reveal('.patch', 4)
    find('.task').textContent = step < 3 ? 'Waiting for prompt' : 'Found fixed width'
    find('.outcome').textContent = step < 4 ? '' : done ? '✓ 12 tests passed' : denied ? 'Tests skipped' : step === 5 ? 'Running tests…' : '✓ Edited tour.css'
    find('.activity strong').textContent = step === 5 ? 'Testing…' : done ? 'Tests passed' : denied ? 'Request denied' : 'Run UI tests?'
    find('.decision').hidden = step !== 4
    find('.result').textContent = done ? '✓ 12 of 12' : denied ? 'No tests ran' : step === 5 ? '✓ Approved' : ''
    find('.waiting').hidden = step >= 4
    find('.changes').hidden = step < 4
    if (!reduced.matches && !step) {
      find('.flow-pointer').animate([
        { left: '91%', top: '21%', opacity: 0 },
        { left: '78%', top: '16%', opacity: 1, offset: .32 },
        { left: '78%', top: '16%', transform: 'scale(.72)', offset: .46 },
        { left: '45.5%', top: '16%', transform: 'none', offset: .76 },
        { left: '54.5%', top: '16%', opacity: 1, offset: .94 },
        { left: '54.5%', top: '16%', opacity: 0 }
      ], { duration, easing: 'ease-in-out' })
    }
    if (step === 1) pulse('capture')
    if (step === 2) pulse('image')
    if (step === 3) pulse('prompt', true)
    if (step === 4) pulse('diff')
    if (step >= 4) pulse('activity', step === 5 || denied)
    schedule()
  }

  function schedule() {
    const play = visible && !document.hidden && !paused && !reduced.matches
    for (const animation of demo.getAnimations({ subtree: true })) {
      if (animation.playState === 'finished') continue
      if (play) animation.play()
      else animation.pause()
    }
    if (timer) {
      clearTimeout(timer)
      timer = null
      remaining = Math.max(0, deadline - performance.now())
    }
    if (!play) return
    deadline = performance.now() + remaining
    timer = setTimeout(() => show(step >= 6 ? 0 : step + 1), remaining)
  }

  function pause(value) {
    paused = value
    toggle.textContent = paused ? 'Resume demo' : 'Pause demo'
    schedule()
  }

  toggle.onclick = () => pause(!paused)
  for (const button of demo.querySelectorAll('.decision button')) {
    button.onclick = () => {
      const approve = button.classList.contains('approve')
      show(approve ? (paused ? 6 : 5) : 7)
    }
  }
  function reset() {
    toggle.hidden = reduced.matches
    show(reduced.matches ? 6 : 0)
    pause(false)
  }
  reset()
  reduced.addEventListener('change', reset)
  document.addEventListener('visibilitychange', schedule)
  new IntersectionObserver(([entry]) => {
    visible = entry.intersectionRatio >= .35
    schedule()
  }, { threshold: .35 }).observe(demo)
})()
