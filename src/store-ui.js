// Shared by the trusted TV shell and the paired phone. Never injected into sites.
(()=>{
  const trigger=document.getElementById('store-open'),phone=!!trigger;
  const host=document.createElement('div');
  document.body.append(host);
  const root=host.attachShadow({mode:'open'});
  root.innerHTML=`
  <style>
    *{box-sizing:border-box}
    dialog{width:min(94vw,1450px);height:89vh;height:89dvh;max-width:none;max-height:none;margin:auto;padding:0;overflow:hidden;
      border:1px solid #394366;border-radius:1.6em;color:#f1f6ff;background:radial-gradient(ellipse at 0 0,#243965,transparent 55%),#0b1225;
      font:500 clamp(15px,1.28vw,24px)/1.35 system-ui,"Segoe UI",sans-serif;box-shadow:0 2em 6em #020617a8}
    dialog::backdrop{background:#040914df}
    dialog[open]{display:flex;flex-direction:column}
    header,nav,footer{display:flex;align-items:center;gap:.55em;flex:none}
    header{justify-content:space-between;padding:1.5em 2em .6em}
    h1{font-size:1.9em;font-weight:700;letter-spacing:-.045em;line-height:1.16;margin:0}
    small{display:block;margin-bottom:.5em}small img{height:1.55em;width:auto;display:block}
    button{color:inherit;background:#ffffff0e;font:inherit;font-weight:620;border:none;border-radius:2em;padding:.62em 1.1em;white-space:nowrap;
      touch-action:manipulation;outline-offset:3px;-webkit-tap-highlight-color:transparent}
    button:hover{background-color:#ffffff20}
    button:focus-visible,.tv button:focus{outline:3px solid #8ae5ff}
    button:disabled{opacity:.6}
    nav{padding:.85em 2em;overflow:auto;scrollbar-width:none}
    nav button[aria-pressed=true],.primary{background:#daf4ff;color:#0c1f37}
    main{overflow-y:auto;padding:.8em 2em 1.2em;overscroll-behavior:contain;scrollbar-color:#42547a transparent;scroll-padding:1em;touch-action:pan-y}
    section{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:.95em}
    .card{border-radius:1em;min-width:0;display:flex;text-align:left;align-items:center;gap:.85em;padding:1em;
      background:linear-gradient(130deg,var(--tint),#182341 90%);border:1px solid #ffffff14;white-space:normal;min-height:6.5em}
    .card:hover,.card:focus{filter:brightness(1.2)}
    .mark{display:grid;flex:none;place-items:center;background:var(--ink);color:var(--fg,#fff);font-weight:800;
      width:2.45em;aspect-ratio:1;border-radius:.68em;font-size:1.35em;letter-spacing:-.06em;box-shadow:0 .25em .6em #0002}
    .copy{min-width:0;display:grid;gap:.4em;overflow-wrap:anywhere}
    .meta{color:#c1cfea;font-size:.77em;font-weight:500}
    .added{color:#81edd5}
    footer{min-height:3.4em;color:#b7c7e4;padding:.85em 2.4em;font-size:.85em;border-top:1px solid #ffffff14}
    [role=alert]{color:#ffccb3}
    .detail{max-width:40em;margin:1em auto;background:#192746;border-radius:1em;padding:1.6em}
    h2{overflow-wrap:anywhere;margin:.65em 0 .3em;letter-spacing:-.025em}
    p{color:#c4d3ec;line-height:1.55;margin:.5em 0 1em}
    .actions{display:flex;flex-wrap:wrap;gap:.7em}
    .note{margin:0 0 1.4em;max-width:54em}
    @media(max-width:1020px){section{grid-template-columns:repeat(3,minmax(0,1fr))}}
    @media(max-width:740px){
     dialog{height:100vh;height:100dvh;width:100vw;border:0;border-radius:0;font-size:15px;padding:env(safe-area-inset-top) 0 env(safe-area-inset-bottom)}
     section{grid-template-columns:repeat(2,minmax(0,1fr));gap:.7em}
     .card{padding:.9em;display:grid;align-content:start;gap:.8em}
     header,nav,main,footer{padding:.85rem 1rem}
     button{min-height:44px}
     .detail{margin:0 auto;padding:1.1em}
     h1{font-size:1.7em}
    }
    @media(max-height:500px){header{padding:.4em 1em}header small{display:none}h1{font-size:1.3em}nav,footer{padding:.35em 1em}}
  </style>
  <dialog aria-labelledby="store-title">
   <header><div><small>KRKOR</small><h1 id="store-title">App Store</h1></div><button id="close">Close</button></header>
   <nav aria-label="Browse apps"></nav><main></main><footer aria-live="polite"></footer>
  </dialog>`;
  const $=q=>root.querySelector(q), dialog=$('dialog'), main=$('main'), nav=$('nav');
  const brand=document.querySelector('.brand img');
  if(brand) $('header small').replaceChildren(brand.cloneNode());
  if(!phone)dialog.className='tv';
  const colors={
   spotify:['S','#1ed760','#061f15'],ytmusic:['▶','#f32645'],twitch:['Tw','#9355f5'],soundcloud:['SC','#f96c20'],
   anghami:['A','#b449dd'],shahid:['ش','#0adaa6','#052426'],applemusic:['♫','#ed405e'],plex:['P','#e8a42c','#271e0e'],
   vimeo:['v','#2499d6'],deezer:['D','#9d48f8'],bandcamp:['bc','#158c9c'],mixcloud:['M','#467bfe'],
   youtube:['▶','#f72636'],netflix:['N','#c8162b'],prime:['P','#0e84cd'],disney:['D+','#3248b8'],vlc:['V','#fa7820'],
  };
  let data=null,tab='Discover',detail='',busy=false,lastScroll=0,epoch=0;
  const tabs=['Discover','My Apps','Music','Video','Windows','Android'];
  const el=(tag,text,cls)=>{const n=document.createElement(tag);if(text)n.textContent=text;if(cls)n.className=cls;return n};
  function button(text,fn,cls){const n=el('button',text,cls);n.onclick=()=>{if(!busy)fn()};return n}
  function message(text,error=false){const foot=$('footer');foot.textContent=text;foot.setAttribute('role',error?'alert':'status')}
  function close(){++epoch;busy=false;dialog.close();loading(null)}
  function focus(n){if(n){n.focus({preventScroll:true});n.scrollIntoView({block:'nearest',inline:'nearest'})}}
  function mark(item){
    const [label,color,fg]=colors[item.id]||['A','#239b79'];
    const m=el('span',label,'mark');m.setAttribute('aria-hidden','true');
    m.style.setProperty('--ink',color);if(fg)m.style.setProperty('--fg',fg);
    return m
  }
  async function request(action,app){
    if(phone)return api('/action',{action,app});
    const res=await fetch('/tv-action',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({action,app})});
    const obj=await res.json();
    if(!res.ok)throw Error(obj.error||'Cannot reach krkor.');
    return obj
  }
  async function perform(action,app){
    if(busy)return;
    busy=true;
    const current=epoch;
    message(action==='open'?'Opening on TV…':action==='android-on'?'Looking for your emulator…':'Updating library…');
    try{
      const result=await request(action,app);
      if(current!==epoch)return;
      if(action==='open'){close();if(phone)refresh();return}
      data=result;
      if(action==='remove')detail='';
      render(app);
      if(action==='install')message('Added to My Apps. Choose Open to start watching or listening.');
      if(action==='remove')message('Removed from My Apps.');
    }catch(e){
      if(current!==epoch){
        if(!phone&&action==='open'&&!dialog.open&&current+1===epoch){dialog.showModal();render()}
        else return
      }
      message(e.message,true)
    }finally{if(current===epoch)busy=false}
  }
  function selectTab(t){detail='';tab=t;lastScroll=0;render()}
  function back(){if(detail){const old=detail;detail='';render(old)}else close()}
  function render(selected){
   nav.replaceChildren();main.replaceChildren();
   for(const t of tabs){
     const n=button(t,()=>selectTab(t));
     n.setAttribute('aria-pressed',String(t===tab));nav.append(n);
   }
   const item=data.items.find(x=>x.id===detail);
   $('#close').textContent=item?'Back':'Close';
   if(item){
    const pane=el('div',null,'detail'),buttons=el('div',null,'actions');
    const note=item.kind==='Windows'?
      (item.available?'Open the installed Windows player in krkor. Close any existing instance first. Some dialogs and controls depend on the player.':'Install VLC in Program Files or extract portable VLC to apps/VideoLAN/VLC beside krkor, then reopen the Store.'):
      item.kind==='Android'?'Uses the connected emulator. Home closes the mirror and leaves the emulator running.':
      (item.fixed?'Included with krkor. ':'Adding this web app saves it in My Apps. ')+'It opens inside krkor. Some services require a subscription or may restrict protected playback.';
    pane.append(mark(item),el('h2',item.name),el('p',note),buttons);
    if(item.available){
      const cmd=item.installed?'open':'install';
      const b=button(item.installed?(phone?'Open on TV':'Open'):'Add to My Apps',()=>perform(cmd,item.id),'primary');
      b.dataset.command=cmd;buttons.append(b)
    }
    if(item.installed&&!item.fixed)buttons.append(button('Remove',()=>perform('remove',item.id)));
    buttons.append(button('Back',back));
    main.append(pane);main.scrollTop=0;focus(buttons.firstChild);
    message(item.available?(item.fixed?'Included':item.installed?'In My Apps':'Ready to add'):'Setup required on your PC.');
    return
   }
   if(tab==='Android'){
    const note=el('div',null,'note');
    note.append(el('p',data.android?'Connected for this session. Install apps in the emulator, then refresh this list. Disconnecting leaves the emulator running.':
      'Android is off. To use it, start a separate Android Studio emulator on the PC and put scrcpy 3+ with adb.exe in the android folder next to krkor. Connecting gives paired remotes access to emulator apps.'));
    if(data.desktop){
     const controls=el('div',null,'actions');
     controls.append(button(data.android?'Refresh apps':'Connect emulator',()=>perform('android-on'),'primary'));
     if(data.android)controls.append(button('Disconnect',()=>perform('android-off')));
     note.append(controls)
    }else if(!data.android)note.append(el('p','Connect from Store → Android on the TV.'));
    main.append(note)
   }
   if(tab==='Windows')main.append(el('p','Use an existing Windows installation. Adding a player creates a shortcut in My Apps.'));
   const grid=el('section');
   const list=data.items.filter(x=>tab==='Discover'?['Music','Video'].includes(x.kind):tab==='My Apps'?x.installed:x.kind===tab);
   if(tab==='My Apps')list.sort((a,b)=>Number(a.fixed)-Number(b.fixed));
   let previous;
   for(const entry of list){
    const card=button('',()=>{lastScroll=main.scrollTop;detail=entry.id;render()},'card');
    card.dataset.app=entry.id;
    const label=entry.available?(entry.fixed?'Included':entry.installed?'✓ Added':entry.kind):'Setup required';
    const copy=el('span',null,'copy');
    copy.append(el('span',entry.name),el('span',label,'meta'+(entry.installed&&entry.available?' added':'')));
    const icon=mark(entry);card.style.setProperty('--tint',icon.style.getPropertyValue('--ink')+'40');
    card.append(icon,copy);grid.append(card);if(entry.id===selected)previous=card
   }
   main.append(grid);main.scrollTop=lastScroll;
   message(tab==='Android'&&!data.android?'Optional • No emulator is started by krkor.':
     phone?'Select an app to manage it or open it on your TV.':'Use arrows to move, OK to select and Back to return.');
   focus(previous||main.querySelector('button')||nav.querySelector('[aria-pressed=true]'))
  }
  function show(){
    if(dialog.open)return;
    ++epoch;dialog.showModal();nav.replaceChildren();main.replaceChildren();
    detail='';lastScroll=0;$('#close').textContent='Close';
    perform('catalog')
  }
  function route(key){
    if(progress.isConnected){if(['home','back','enter'].includes(key))request('open','home');return true}
    if(!dialog.open)return false;
    if(key==='back'){back();return true}
    if(key==='home'){close();return true}
    const current=root.activeElement;
    if(key==='enter'){current?.click();return true}
    const dir={left:[-1,0],right:[1,0],up:[0,-1],down:[0,1]}[key];
    if(!dir||!current)return true;
    const center=n=>{const r=n.getBoundingClientRect();return [r.x+r.width/2,r.y+r.height/2]};
    const [x,y]=center(current);
    let best=null,score=Infinity;
    for(const n of root.querySelectorAll('button')){
      if(n===current)continue;
      const [u,v]=center(n),dx=u-x,dy=v-y,along=dx*dir[0]+dy*dir[1],side=Math.abs(dx*dir[1]-dy*dir[0]);
      if(along<5||(!dir[1]&&side>current.offsetHeight/2))continue;
      const cost=along+side*2;
      if(cost<score){best=n;score=cost}
    }
    focus(best);return true
  }
  window.addEventListener('keydown',e=>{
    if(!dialog.open)return;
    const key={Escape:'back',Backspace:'back',Enter:'enter',ArrowRight:'right',ArrowLeft:'left',ArrowDown:'down',ArrowUp:'up'}[e.key];
    if(key){e.preventDefault();e.stopImmediatePropagation();route(key)}
  },true);
  dialog.oncancel=e=>{e.preventDefault();back()};
  $('#close').onclick=back;
  if(trigger)trigger.onclick=show;
  const nativeBar=el('div');
  function native(name){
    nativeBar.remove();
    if(!name||phone)return;
    nativeBar.style.cssText='position:fixed;top:0;left:0;right:0;height:56px;z-index:2147483600;display:flex;align-items:center;gap:20px;padding:0 18px;background:#0c1427;color:#fff;font:600 16px system-ui';
    nativeBar.replaceChildren(button('‹  Home',()=>request('open','home')),el('b',name),el('span','Use the remote to return Home','meta'));
    root.append(nativeBar)
  }
  const progress=el('div');
  function loading(name){
    progress.remove();
    if(!name||phone)return;
    progress.style.cssText='position:fixed;inset:0;z-index:2147483599;background:#0e1830f7;color:white;display:grid;justify-items:center;align-content:center;gap:24px;font:600 26px system-ui';
    progress.replaceChildren(el('strong','Opening '+name+'…'),button('Cancel',()=>request('open','home')));
    root.append(progress)
  }
  window.storeUI={show,close,route,native,loading};
})();
