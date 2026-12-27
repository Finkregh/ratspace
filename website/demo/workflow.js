(() => {
  const section = document.querySelector('#components')
  const demo = section.querySelector('.workflow')
  const find = selector => demo.querySelector(selector)
  const toggle = section.querySelector('figcaption button')
  const caption = section.querySelector('figcaption span')
  const reduced = matchMedia('(prefers-reduced-motion: reduce)')
  const scenes = [
    ['The booking button cuts off its label.', 'shop', 1750],
    ['Choose Window Capture from the component picker.', 'picker', 2550],
    ['Window Capture takes the first screenshot.', 'shot', 1850],
    ['Connect the screenshot to Prompt Builder.', 'builder', 2100],
    ['Send the prompt and screenshot to Codex.', 'command', 2200],
    ['Codex removes the fixed button width.', 'command', 1850],
    ['Check the live page against the original screenshot.', 'shop', 3800]
  ]
  const last = scenes.length - 1
  let step = 0
  let visible = false
  let paused = false
  let remaining = 0
  let deadline = 0
  let timer

  function pulse(name) {
    if (reduced.matches) return
    const wire = find(`.signals use[href="#${name}-wire"]`)
    wire.animate([
      { strokeDashoffset: 0, opacity: 0 },
      { opacity: 1, offset: .1 },
      { opacity: 1, offset: .9 },
      { strokeDashoffset: -1, opacity: 0 }
    ], { duration: 720, delay: 330 })
  }

  function show(index) {
    step = index
    const [description, active, duration] = scenes[index]
    caption.textContent = description
    remaining = duration
    clearTimeout(timer)
    timer = null
    demo.classList.toggle('fixed', step === last)
    for (const pane of demo.querySelectorAll('.pane')) {
      pane.classList.toggle('active', pane.classList.contains(active))
    }
    function reveal(selector, shown) {
      const element = find(selector)
      element.classList.toggle('pending', !shown)
      element.inert = !shown
    }
    reveal('.picker', step === 1)
    reveal('.shot', step >= 2)
    reveal('#capture-wire', step >= 2)
    reveal('.builder', step >= 3)
    reveal('#image-wire', step >= 3)
    reveal('#prompt-wire', step >= 4)
    find('.builder b').textContent = step < 4 ? 'Ctrl+P  Paste + Enter' : '✓ Sent to Codex'
    find('.task').textContent = step < 4 ? 'Waiting for a prompt' : 'Fix the clipped booking button.'
    find('.outcome').textContent = step < 4 ? '' : step === 4 ? 'Reading tour.png…' :
      step === 5 ? 'Editing tour.css…' : '✓ 12 tests passed'
    if (step === 1 && !reduced.matches) {
      const choice = find('.choice').getBoundingClientRect()
      const box = demo.getBoundingClientRect()
      // The selected row shifts with the pane's font and aspect ratio.
      const y = (choice.top + choice.height / 2 - box.top) * 100 / box.height + '%'
      find('.flow-pointer').animate([
        { left: '44%', top: '21%', opacity: 0 },
        { left: '70%', top: '18%', opacity: 1, offset: .36 },
        { left: '77%', top: y, offset: .59 },
        { left: '77%', top: y, transform: 'scale(.72)', offset: .74 },
        { left: '77%', top: y, transform: 'none', opacity: 1, offset: .87 },
        { left: '77%', top: y, opacity: 0 }
      ], { duration, easing: 'ease-in-out' })
    }
    if (step === 2) pulse('capture')
    if (step === 3) pulse('image')
    if (step === 4) pulse('prompt')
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
    timer = setTimeout(() => show(step === last ? 0 : step + 1), remaining)
  }

  function pause(value) {
    paused = value
    toggle.textContent = paused ? 'Resume demo' : 'Pause demo'
    schedule()
  }

  toggle.onclick = () => pause(!paused)
  function reset() {
    toggle.hidden = reduced.matches
    show(reduced.matches ? last : 0)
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
