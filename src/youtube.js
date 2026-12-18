// YouTube-only presentation. Keep the real player and its own quality controls.
// The service chooses which formats can play on this device and account.
(() => {
  if(window!==window.top || location.hostname!=='www.youtube.com')return;
  const watch=()=>location.pathname==='/watch';
  const listing=()=>location.pathname==='/'||location.pathname==='/results';
  // Ignore bootstrap, tracking and player-state URL changes on the same screen.
  const route=()=>{
    const params=new URLSearchParams(location.search);
    if(watch())return '/watch?'+(params.get('v')||'');
    if(location.pathname==='/results')return '/results?'+(params.get('search_query')||'');
    return location.pathname;
  };
  const player=()=>document.querySelector('#movie_player');
  const movie=()=>player()?.querySelector('video');
  const wait=ms=>new Promise(r=>setTimeout(r,ms));
  let layer,cover,menu,tip,tipTimer,coverTimer,showing=false,waiting=false,session=0,index=0,rows=[],path=[],current='',bound,firstFrame=false;
  function node(type,txt,cls){
    const n=document.createElement(type);if(txt)n.textContent=txt;if(cls)n.className=cls;return n
  }
  function init(){
    if(layer?.isConnected||!document.documentElement)return;
    layer=node('div');layer.id='krkor-video-controls';
    layer.style.cssText='all:initial!important;position:fixed!important;inset:0!important;z-index:2147483645!important;pointer-events:none!important;display:block!important;cursor:none!important';
    const shadow=layer.attachShadow({mode:'closed'}),sheet=node('style');
    sheet.textContent='*{box-sizing:border-box;cursor:none!important;font-family:system-ui;color:#fff}[hidden]{display:none!important}.cover{position:absolute;inset:0;background:#080c15;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:1em;font-size:clamp(18px,2.1vw,42px);font-weight:660;letter-spacing:-.04em}.cover:before{content:"";display:block;width:2.7em;height:1.85em;border-radius:.52em;background:linear-gradient(100deg,#ed1436,#ff4747)}.cover:after{content:"";position:absolute;top:calc(50% - 1em);border:.37em solid transparent;border-left:.6em solid #fff;margin-left:.51em}.menu{pointer-events:auto;position:absolute;right:3.8vw;top:50%;transform:translateY(-50%);background:#101725fa;border:1px solid #ffffff30;border-radius:1em;padding:1.1em;box-shadow:0 1em 6em #0009;min-width:22vw;max-height:87vh;overflow:auto;scrollbar-width:none;font-size:clamp(16px,1.43vw,36px)}h2{margin:0 .4em .7em;font-size:1.24em}.menu button{display:flex;align-items:center;justify-content:space-between;gap:1em;width:100%;padding:.54em .72em;border:none;text-align:left;border-radius:.55em;font:inherit;color:#ecf3ff;background:none}.menu button.selected{background:#fff;color:#0c1425}.tip{position:absolute;bottom:15%;left:50%;transform:translateX(-50%);font-size:clamp(16px,1.4vw,38px);background:#101725ed;border:1px solid #ffffff35;padding:.65em 1.2em;border-radius:1em}';
    cover=node('div','YouTube','cover');menu=node('div',null,'menu');tip=node('div',null,'tip');
    cover.hidden=menu.hidden=tip.hidden=true;
    shadow.append(sheet,cover,menu,tip);document.documentElement.append(layer);
    const style=node('style');
    style.textContent=[
      'html[data-kr-video],html[data-kr-video] body{background:#000!important;overflow:hidden!important;scrollbar-width:none!important;margin:0!important}',
      'html[data-kr-video] [data-kr-ancestor]{overflow:visible!important;contain:none!important;content-visibility:visible!important;clip-path:none!important;transform:none!important;filter:none!important;perspective:none!important;will-change:auto!important;isolation:auto!important;z-index:auto!important;max-width:none!important;max-height:none!important}',
      'html[data-kr-video] ytd-app{visibility:hidden!important}',
      'html[data-kr-video] #movie_player{visibility:visible!important;position:fixed!important;inset:0!important;z-index:2147483100!important;width:100vw!important;height:100vh!important;max-width:none!important;max-height:none!important;background:#000!important;transform:none!important;overflow:hidden!important}',
      'html[data-kr-video] #movie_player .html5-video-container{position:absolute!important;inset:0!important;width:100%!important;height:100%!important}',
      'html[data-kr-video] #movie_player video{position:absolute!important;object-fit:contain!important;inset:0!important;height:100%!important;width:100%!important;max-width:none!important;max-height:none!important}',
      'html[data-kr-quality] .ytp-settings-menu{opacity:0!important;pointer-events:none!important}',
      'html[data-kr-video] ytd-popup-container,html[data-kr-video] tp-yt-iron-overlay-backdrop{visibility:visible!important}'
    ].join('\n');
    document.documentElement.append(style);
  }
  function notice(msg){
    init();if(!tip)return;
    tip.textContent=msg;tip.hidden=false;clearTimeout(tipTimer);tipTimer=setTimeout(()=>tip.hidden=true,2400)
  }
  function reveal(){if(cover)cover.hidden=true;clearTimeout(coverTimer)}
  function loading(){
    init();if(!cover)return;
    cover.hidden=false;clearTimeout(coverTimer);coverTimer=setTimeout(reveal,6500)
  }
  function cleanup(){
    document.documentElement.removeAttribute('data-kr-video');
    for(const n of path)n.removeAttribute('data-kr-ancestor');path=[];bound=null;firstFrame=false;closeMenu();
  }
  function fit(){
    if(!watch())return;
    const p=player();if(!p)return;
    if(bound!==p||p.parentElement!==path[0]){
      for(const el of path)el.removeAttribute('data-kr-ancestor');
      path=[];bound=p;
      for(let el=p.parentElement;el&&el!==document.body;el=el.parentElement){
        el.setAttribute('data-kr-ancestor','');path.push(el);
      }
      document.documentElement.setAttribute('data-kr-video','');
      requestAnimationFrame(()=>window.dispatchEvent(new Event('resize')));
    }
    if(p.querySelector('.ytp-error-content-wrap, .ytp-error-screen')||p.classList.contains('ad-showing')){reveal();return}
    const v=movie();
    if(!v||firstFrame||v.readyState<2||!v.videoWidth)return;
    firstFrame=true;
    const done=()=>{if(watch()&&bound===p)reveal()};
    if(v.requestVideoFrameCallback&&!v.paused){v.requestVideoFrameCallback(done);setTimeout(done,700)}else requestAnimationFrame(done)
  }
  function page(){
    init();if(!layer)return;
    const next=route();
    if(current!==next){
      current=next;cleanup();
      if(watch()||listing())loading();else reveal();
    }
    if(watch())fit();
    if(location.pathname==='/'&&window.krkorTvActive?.())reveal()
  }
  function go(url){
    const dst=new URL(url,location.href);
    if(!['youtube.com','www.youtube.com','m.youtube.com'].includes(dst.hostname))return;
    if(dst.pathname.startsWith('/shorts/')){
      const id=dst.pathname.split('/')[2];dst.pathname='/watch';dst.searchParams.set('v',id);
    }
    dst.hostname='www.youtube.com';dst.protocol='https:';
    if(dst.pathname==='/watch'&&listing()){
      try{sessionStorage.setItem('krkor-return',location.pathname+location.search)}catch{}
    }
    loading();location.assign(dst.href)
  }
  function back(){
    if(showing||waiting){closeMenu();return}
    if(document.fullscreenElement){document.exitFullscreen().catch(()=>{});return}
    if(watch()){
      let prev='/';try{const s=sessionStorage.getItem('krkor-return');if(s?.startsWith('/results?'))prev=s}catch{}
      go(prev);return
    }
    window.krkorTVBack?.()
  }
  function dismissNative(){
    const b=player()?.querySelector('.ytp-settings-button');
    if(b?.getAttribute('aria-expanded')==='true')b.click();
    document.documentElement.removeAttribute('data-kr-quality')
  }
  function closeMenu(){
    session++;if(showing||waiting)dismissNative();
    showing=false;waiting=false;rows=[];if(menu){menu.hidden=true;menu.replaceChildren()}
  }
  function highlight(i){
    index=Math.max(0,Math.min(rows.length-1,i));
    [...menu.querySelectorAll('button')].forEach((b,j)=>{b.classList.toggle('selected',j===index);if(j===index)b.scrollIntoView({block:'nearest'})})
  }
  function choose(i){
    const item=rows[i];if(!item)return;
    if(!item.el.isConnected){closeMenu();notice('Video changed. Open Quality again.');return}
    item.el.click();closeMenu();notice('Quality · '+item.label)
  }
  async function quality(){
    if(showing||waiting){closeMenu();return}
    if(!watch()||!movie()){notice('Play a video to choose its quality.');return}
    const p=player(),btn=p?.querySelector('.ytp-settings-button');
    if(!btn||p.classList.contains('ad-showing')){notice('Quality is unavailable right now.');return}
    if(document.fullscreenElement)await document.exitFullscreen().catch(()=>{});
    const stamp=++session;waiting=true;document.documentElement.setAttribute('data-kr-quality','');
    const items=()=>Array.from(p.querySelectorAll('.ytp-settings-menu .ytp-menuitem')).filter(el=>el.getBoundingClientRect().height>0);
    if(btn.getAttribute('aria-expanded')==='true')btn.click();
    btn.click();
    try{
      let options=[];
      for(let turn=0;turn<30&&stamp===session;turn++){
        await wait(65);if(stamp!==session)return;
        const all=items();
        options=all.filter(e=>e.getAttribute('role')==='menuitemradio'||e.hasAttribute('aria-checked')&&/\d{3,4}p/.test(e.textContent));
        if(options.some(e=>/\d{3,4}p/.test(e.textContent)))break;
        if(turn>0&&all.length){
          const q=all.find(el=>el.getAttribute('role')==='menuitem'&&(/quality|الجودة/i.test(el.querySelector('.ytp-menuitem-label')?.textContent||'')||/\d{3,4}p/.test(el.querySelector('.ytp-menuitem-content')?.textContent||'')));
          if(q&&!q.dataset.krOpen){q.dataset.krOpen='1';q.click();delete q.dataset.krOpen;await wait(270)}
        }
      }
      if(stamp!==session)return;
      rows=options.map(el=>({el,label:el.textContent.replace(/\s+/g,' ').trim().slice(0,50),selected:el.getAttribute('aria-checked')==='true'})).filter(v=>v.label&&v.el.isConnected);
      if(!rows.length)throw Error('no rows');
      menu.replaceChildren(node('h2','Video quality'));
      rows.forEach((item,i)=>{const b=node('button',item.label+(item.selected?'   ✓':''));b.onclick=()=>choose(i);b.onpointermove=()=>highlight(i);menu.append(b)});
      waiting=false;showing=true;menu.hidden=false;highlight(rows.findIndex(x=>x.selected))
    }catch{if(stamp===session){closeMenu();notice('No alternative quality is available for this video.')}}
  }
  function key(k){
    if(showing||waiting){
      if(k==='Escape'||k==='ArrowLeft'){closeMenu();return true}
      if(showing){
        if(k==='ArrowUp')highlight(index-1);
        if(k==='ArrowDown')highlight(index+1);
        if(k==='Enter')choose(index);
      }
      return true
    }
    if(!watch())return false;
    if(k==='Escape'){back();return true}
    if(k==='ArrowUp'||k.toLowerCase()==='q'){quality();return true}
    if(k==='Enter'||k===' '){window.krkorPlay?.('play');return true}
    if(k==='ArrowRight'||k==='ArrowLeft'){window.krkorPlay?.(k==='ArrowRight'?'next':'prev');return true}
    return false
  }
  window.krkorYT={go,quality,back,route,ready:reveal,watch,menu:()=>showing||waiting};
  window.addEventListener('keydown',e=>{
    if(e.ctrlKey||e.metaKey||e.altKey||e.target.matches?.('input,textarea,[contenteditable=true]'))return;
    if(key(e.key)){e.preventDefault();e.stopImmediatePropagation()}
  },true);
  window.addEventListener('yt-navigate-finish',page);
  window.addEventListener('pageshow',page);
  window.addEventListener('popstate',page);
  document.addEventListener('DOMContentLoaded',page,{once:true});
  document.addEventListener('loadeddata',fit,true);
  document.addEventListener('playing',fit,true);
  let prevUrl='';
  setInterval(()=>{if(location.href!==prevUrl){prevUrl=location.href;page()}else if(watch()&&(!bound?.isConnected||!firstFrame))fit()},350);
  if(document.documentElement)page();else new MutationObserver((_,obs)=>{if(document.documentElement){obs.disconnect();page()}}).observe(document,{childList:true});
})();
