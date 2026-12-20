const items = [...document.querySelectorAll('button')]
let current = 0, held = '', next = 0, timer
function choose(index) {
  current = (index + items.length) % items.length
  items.forEach((el,j) => el.classList.toggle('active',j===current))
  items[current].focus({preventScroll:true})
}
items.forEach((el,j)=>{
  el.onfocus=()=>{if(j!==current) choose(j)}
  el.onclick=()=>{
    choose(j)
    const label=document.querySelector('output')
    label.textContent='Selecionado · '+el.innerText
    clearTimeout(timer)
    timer=setTimeout(()=>label.textContent='',1400)
  }
})
choose(0)
document.addEventListener('keydown',e=>{
  if(['ArrowLeft','ArrowUp','ArrowRight','ArrowDown'].includes(e.key)){
    e.preventDefault()
    choose(current+(['ArrowLeft','ArrowUp'].includes(e.key)?-1:1))
  }
})
function readPad(time){
  const pad=Array.from(navigator.getGamepads?.()||[]).find(p=>p?.mapping==='standard')
  const down=k=>pad?.buttons[k]?.pressed
  const key=down(0)?'A':down(12)||down(14)||pad?.axes[0]<-.55||pad?.axes[1]<-.55?'prev':down(13)||down(15)||pad?.axes[0]>.55||pad?.axes[1]>.55?'next':''
  if(key && (held!==key || (time>next && key!=='A'))){
    if(key==='A') items[current].click()
    else choose(current+(key==='prev'?-1:1))
    next=time+(held===key?160:390)
  }
  held=key
  requestAnimationFrame(readPad)
}
requestAnimationFrame(readPad)
document.addEventListener('keydown',e=>document.body.classList.toggle('tab',e.key==='Tab'))
