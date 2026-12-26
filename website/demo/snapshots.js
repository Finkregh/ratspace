const find = selector => document.querySelector(selector)
const desktop = find('.desktop')
const contents = find('.contents')
const cue = find('.cue')
const next = find('.next')
const box = find('.box')
let origin, name, timer

function step(id) {
  clearTimeout(timer)
  origin = null
  desktop.classList.remove('dragging')
  desktop.dataset.step = id
  if (id === 'select') {
    find('.duplicate')?.remove()
    cue.textContent = 'Drag around both panes or try the example.'
    contents.textContent = 'Drag across pane centers to save a workflow'
    next.textContent = 'Show selection →'
  } else if (id === 'name') {
    cue.textContent = 'Name your snapshot.'
    contents.innerHTML = 'Name this snapshot<input aria-label="Snapshot name" maxlength="32" value="review">'
    const input = find('input')
    input.focus({preventScroll:true})
    input.select()
    next.textContent = 'Save ↵'
  } else if (id === 'restore') {
    cue.textContent = 'Open Snapshots again and pick your workflow.'
    contents.innerHTML = 'Drag across pane centers to save a workflow<br><button></button>'
    const button = contents.querySelector('button')
    button.textContent = '› ' + name
    button.onclick = advance
    next.textContent = 'Restore ↵'
  } else {
    cue.textContent = 'A fresh copy with its own connection.'
    const copy = find('.group').cloneNode(true)
    copy.classList.add('duplicate')
    copy.querySelector('.terminal .body').innerHTML = '<strong>~/orbit</strong> on <b>main</b><br><b>❯</b> <i class="caret"></i>'
    desktop.append(copy)
    next.textContent = 'Try again →'
  }
}

function advance() {
  switch (desktop.dataset.step) {
    case 'select':
      if (origin) return
      desktop.classList.add('dragging')
      box.getAnimations().forEach(a => a.cancel())
      Object.assign(box.style, {left:'3%',top:'26%',width:'94%',height:'61%'})
      if (!matchMedia('(prefers-reduced-motion: reduce)').matches)
        box.animate([{width:0,height:0},{width:'94%',height:'61%'}],{duration:680,easing:'ease-out'})
      timer = setTimeout(() => step('name'), 1050)
      break
    case 'name':
      name = find('input').value
      if (!/^[a-z0-9][a-z0-9_.-]{0,31}$/i.test(name)) {
        cue.textContent = 'Start with a letter or digit. Use letters, digits, . _ -'
        return
      }
      step('restore')
      break
    case 'restore': step('copy'); break
    case 'copy': step('select')
  }
}

function position(event) {
  const {left,top,width,height} = desktop.getBoundingClientRect()
  return [(event.clientX-left)/width*100,(event.clientY-top)/height*100]
}
desktop.onpointerdown = event => {
  if (desktop.dataset.step !== 'select' || !event.isPrimary || event.button !== 0) return
  clearTimeout(timer)
  box.getAnimations().forEach(a => a.cancel())
  desktop.setPointerCapture(event.pointerId)
  origin = position(event)
  desktop.classList.add('dragging')
  desktop.onpointermove(event)
}
desktop.onpointermove = event => {
  if (!origin || !event.isPrimary) return
  const [x,y] = position(event)
  Object.assign(box.style, {
    left: Math.min(origin[0],x)+'%', top: Math.min(origin[1],y)+'%',
    width: Math.abs(x-origin[0])+'%', height: Math.abs(y-origin[1])+'%'
  })
}
desktop.onpointerup = event => {
  if (!origin || !event.isPrimary) return
  const [x,y] = position(event)
  if (Math.min(origin[0],x)<=25.5 && Math.max(origin[0],x)>=74.5 &&
      Math.min(origin[1],y)<=56 && Math.max(origin[1],y)>=56) step('name')
  else {
    step('select')
    cue.textContent = 'Include both pane centers. Try again.'
  }
}
desktop.onpointercancel = () => { if (origin) step('select') }
document.onkeydown = event => {
  if (event.key === 'Escape') step('select')
  if (event.key === 'Enter' && event.target.tagName !== 'BUTTON') advance()
}
find('.back').onclick = () => step('select')
next.onclick = advance
step('select')
