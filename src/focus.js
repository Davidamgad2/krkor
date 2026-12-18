// Directional navigation for TV cards. Only handles actual keyboard input in the
// main frame. Native fields, video controls, and modal forms retain their keys.
(() => {
  if (window !== window.top) return;
  const directions = {ArrowLeft: [-1,0], ArrowRight: [1,0], ArrowUp: [0,-1], ArrowDown: [0,1]};
  const selectors = [
    'a[href]', 'button', 'input:not([type=hidden])', 'select', '[role=button]', '[role=link]',
    '[role=tab]', '[role=menuitem]', '[role=option]', '[role=checkbox]', '[tabindex="0"]'
  ].join(',');
  let selected, frame;
  function clear() {
    selected = null;
    frame?.remove();
    frame = null;
  }
  function outline() {
    if (!selected?.isConnected || document.fullscreenElement) return clear();
    const r = selected.getBoundingClientRect();
    if (!frame) {
      frame = document.createElement('div');
      frame.setAttribute('aria-hidden','true');
      frame.style.cssText = 'position:fixed;z-index:2147483646;pointer-events:none;box-sizing:border-box;border-radius:12px;outline:3px solid white;box-shadow:0 0 0 6px #4a83f5,0 0 22px #4e8fffab';
      document.documentElement.append(frame);
    }
    Object.assign(frame.style,{left:(r.left-2)+'px',top:(r.top-2)+'px',width:(r.width+4)+'px',height:(r.height+4)+'px'});
  }
  function focus(target) {
    selected = target;
    if (!target.matches('input,select')) target.focus({preventScroll:true});
    target.scrollIntoView({behavior:'instant',block:'nearest',inline:'nearest'});
    outline();
  }
  function visibleCard(el) {
    if (el.matches(':disabled,[aria-disabled=true]') || el.closest('[inert],[aria-hidden=true]')) return;
    const r = el.getBoundingClientRect();
    if (r.width < 18 || r.height < 18 || r.right < 4 || r.left > innerWidth - 4 ||
        r.bottom < -innerHeight * .6 || r.top > innerHeight * 1.6 ||
        (r.width >= innerWidth*.94 && r.height > innerHeight*.84)) return;
    const style = getComputedStyle(el);
    if (style.visibility !== 'visible' || style.display === 'none' || style.opacity === '0' || style.pointerEvents === 'none') return;
    return {el, x:r.left+r.width/2, y:r.top+r.height/2, r};
  }
  function handle(e) {
    if(window.krkorTvActive?.())return;
    if (!e.isTrusted || e.altKey || e.ctrlKey || e.metaKey || e.isComposing || document.fullscreenElement) return;
    if (!directions[e.key] && e.key !== 'Enter') return;
    const active = document.activeElement;
    if (active?.isContentEditable || active?.matches('input,textarea,select,video,[role=textbox],[role=slider],iframe')) return;
    if (document.querySelector('input[type=password]')) return;
    for (const video of document.querySelectorAll('video')) {
      const r = video.getBoundingClientRect();
      if (r.width > innerWidth*.43 && r.height > innerHeight*.36 && r.bottom>0 && r.top<innerHeight) return clear();
    }
    if (selected && !selected.isConnected) clear();
    if (e.key === 'Enter') {
      if (!selected) return;
      e.preventDefault();
      e.stopImmediatePropagation();
      const el = selected;
      clear();
      el.focus({preventScroll:true});
      el.click();
      return;
    }
    const root = document.querySelector('[aria-modal="true"],dialog[open]') || document;
    const [dx,dy] = directions[e.key];
    const prev = selected && visibleCard(selected);
    let target, best = Infinity;
    for (const el of root.querySelectorAll(selectors)) {
      if (el===selected) continue;
      const v=visibleCard(el);
      if (!v) continue;
      const {x,y,r} = v;
      let score;
      if (!prev) {
        if (y<0 || y>=innerHeight || x<0 || x>=innerWidth) continue;
        // Favour large video cards over the site's header and side navigation.
        score = y + x*.38 - (r.width>=145 && r.height>=78 ? innerHeight*.66 : 0);
      } else {
        const along = dx ? (x-prev.x)*dx : (y-prev.y)*dy;
        if (along < 6) continue;
        const across = Math.abs(dx ? y-prev.y : x-prev.x);
        const overlap = dx ? Math.min(r.bottom,prev.r.bottom)-Math.max(r.top,prev.r.top)
                           : Math.min(r.right,prev.r.right)-Math.max(r.left,prev.r.left);
        score = along + across*1.7 + (overlap<=0 ? 115 : 0);
      }
      if (score>=best) continue;
      if (y>0 && y<innerHeight && x>0 && x<innerWidth) {
        const top = document.elementFromPoint(x,y);
        if (top && !el.contains(top) && !top.contains(el)) continue;
      }
      best=score;target=el;
    }
    if (!target) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    focus(target);
  }
  window.addEventListener('keydown',handle,true);
  window.addEventListener('pointermove',clear,true);
  window.addEventListener('scroll',()=>{if(selected) outline()},true);
  window.addEventListener('resize',clear);
  window.addEventListener('pagehide',clear);
})();
