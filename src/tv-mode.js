// TV-only interface. Catalog entries stay in the provider webview; no credential
// fields, card data or session cookies are sent to the phone or to krkor's API.
(() => {
  if (window !== window.top || location.protocol !== 'https:') return;
  const id=window.krkorService;
  const services={
    youtube:['YouTube','youtube.com','#ff414e','#571326','https://www.youtube.com/','https://www.youtube.com/results?search_query=', ['Music','Gaming','Live','Sport','Travel','Technology','Science','Cooking']],
    netflix:['Netflix','netflix.com','#ff4153','#4a0d20','https://www.netflix.com/','https://www.netflix.com/search?q=', ['Thrillers','Comedy','Drama','Documentaries','Sci-Fi','Animation','Action','Romance']],
    prime:['Prime Video','primevideo.com','#41ccff','#063b69','https://www.primevideo.com/','https://www.primevideo.com/search/ref=atv_nb_sr?phrase=', ['Movies','Series','Action','Comedy','Drama','Mystery','Fantasy','Documentaries']],
    disney:['Disney+','disneyplus.com','#53f0ee','#073858','https://www.disneyplus.com/','https://www.disneyplus.com/search', ['Disney','Pixar','Marvel','Star Wars','National Geographic','Animation','Adventure','Classics']]
  };
  const [name,host,accent,tint,home,searchUrl,topics]=services[id];
  const originOK=location.hostname===host||location.hostname.endsWith('.'+host);
  const isHome=()=> /^\/(?:[a-z]{2}(?:-[a-z]{2})?\/?)?(?:(?:home|browse|storefront\/home|browse\/home|gp\/video\/storefront)\/?)?$/i.test(location.pathname);
  const isResults=()=>id==='youtube'?location.pathname==='/results':/\/search(?:\/|$)/.test(location.pathname)&&!!document.querySelector('a[href*="/watch/"],a[href*="/detail/"],a[href*="/browse/entity-"]');
  const isVideo=()=>/\/(watch|shorts|play|video|live|player)\b/i.test(location.pathname);
  const returnHome=()=>location.href='https://krkor.invalid/home';
  const navigate=url=>window.krkorYT?window.krkorYT.go(url):location.assign(url);
  const route=()=>window.krkorYT?.route()||location.href;
  let visible=false,session='',root,hostEl,focusId='open',lastEntries='',timer,interacted=false,bypass=false;
  const esc=t=>String(t).replace(/[&<>"']/g,s=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'})[s]);
  function glyph(path){return '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" stroke-linecap="round"><path d="'+path+'"/></svg>'}
  const play=glyph('M7 4L20 12 7 20Z');
  const search=glyph('M19 10a8 8 0 1 1-16 0 8 8 0 1 1 16 0M17 16l5 6');
  const homeIcon=glyph('M3 10l9-7 9 7v10H14v-6h-4v6H3Z');
  const arrow=glyph('M5 12h15m-7-7 7 7-7 7');
  const logos={
    youtube:'<span class="yt"><i></i></span>YouTube',netflix:'<b class="netflix">NETFLIX</b>',
    prime:'<b class="prime">prime <em>video</em><svg viewBox="0 0 150 17"><path d="M8 2 Q65 24 115 2 Q81 30 8 2" fill="currentColor"/></svg></b>',
    disney:'<b class="disney">Disney<span>+</span></b>'
  };
  const shape=[
    'M9 18V5l11-2v13M9 18a3 3 0 1 1-3-3h3M20 16a3 3 0 1 1-3-3h3',
    'M9 6H6C3 6 1 19 4 19l5-4h6l5 4c3 0 1-13-2-13H9M6 10h4m-2-2v4m7-1h.1m2-2h.1',
    'M12 5v14M8 8a6 6 0 0 0 0 8m8-8a6 6 0 0 1 0 8M5 4a11 11 0 0 0 0 16M19 4a11 11 0 0 1 0 16',
    'M6 3h12v6a6 6 0 0 1-12 0zM6 6H2v2q0 4 5 4m11-6h4v2q0 4-5 4m-5 3v5m-4 1h8',
    'M3 20l6-12 4 6 3-4 6 10ZM15 4a2 2 0 1 0 4 0 2 2 0 1 0-4 0',
    'M3 4h18v13H3zM8 21h8m-4-4v4',
    'M9 3h6m-5 1v6L4 20h16l-6-10V4M8 14h8',
    'M3 11h18a9 9 0 0 1-18 0M8 7l-1-4m5 4V2m4 5 1-4'
  ];
  const styles=':host{all:initial;position:fixed;inset:0;z-index:2147483630;display:block;--accent:'+accent+';--tint:'+tint+';font:500 clamp(15px,1.42vw,40px)/1.3 "Segoe UI",system-ui;color:#f6f8ff;background:#070b12;overflow:auto;scrollbar-width:none;cursor:none!important}:host([hidden]){display:none!important}*{box-sizing:border-box;cursor:none!important}button,input{font:inherit;color:inherit;border:0}button{padding:0;background:none;text-align:left}button:focus,input:focus{outline:0}button:focus-visible,button.focused,input:focus{outline:.17em solid white;outline-offset:.2em;transform:scale(1.025);box-shadow:0 0 0 .35em #14192844}button{transition:transform .12s ease;border-radius:.55em}svg{width:1.25em;height:1.25em;flex:none}header{height:5.4em;display:flex;align-items:center;gap:1.8em;padding:0 4.5vw;position:sticky;top:0;z-index:3;background:linear-gradient(#080b12 60%,#080b12ed)}.logo{font-size:1.6em;font-weight:800;letter-spacing:-.06em;display:flex;align-items:center;gap:.18em;margin-right:auto}.yt{display:grid;place-items:center;background:#ff1425;border-radius:.26em;width:1.2em;height:.83em}.yt i{border:.21em solid transparent;border-left:.36em solid white;transform:translateX(28%)}.netflix{font-family:Impact,sans-serif;letter-spacing:.025em;color:#ff2331}.prime{position:relative;letter-spacing:-.045em}.prime em{font-style:normal;color:#49bfff}.prime svg{position:absolute;width:79%;top:77%;left:12%;height:.5em;color:#4dcfff}.disney{font:italic bold 1.05em Georgia;position:relative;border-top:2px solid #6fddff;border-radius:60%}.disney span{font-family:system-ui;font-style:normal}header button,.primary,.secondary{display:flex;align-items:center;gap:.55em;font-weight:650;padding:.65em 1.05em;border-radius:1.8em}header button{font-size:.91em;color:#d9ddea}header button.focused{background:#232b3b}header .return{background:#192131}main{padding:0 4.5vw 5vw}.hero{position:relative;border-radius:1.35em;overflow:hidden;min-height:clamp(17em,39vh,27em);display:flex;align-items:center;background:radial-gradient(ellipse at 82% 44%,var(--tint),transparent 69%),linear-gradient(110deg,#111725,var(--tint))}.art,.poster,.fade{position:absolute;inset:0;pointer-events:none}.poster{left:auto;width:67%;height:100%;object-fit:cover}.fade{background:linear-gradient(90deg,#101521 12%,#101521e6 34%,transparent 85%)}.art{display:flex;justify-content:flex-end;align-items:center;padding-right:10%;overflow:hidden}.disc{height:88%;aspect-ratio:1;border:1px solid #ffffff35;border-radius:50%;display:grid;place-items:center;transform:rotate(-15deg);background:linear-gradient(150deg,#ffffff16,transparent 62%);box-shadow:0 0 0 2.8em #ffffff08,0 0 0 5.8em #ffffff06,0 0 0 9.5em #ffffff04}.disc svg{width:44%;height:auto;stroke:var(--accent);stroke-width:1;filter:drop-shadow(0 0 1em var(--accent));transform:rotate(15deg)}.intro{position:relative;z-index:1;width:66%;padding:2em 2.3em}.eyebrow{color:var(--accent);font-weight:750;text-transform:uppercase;letter-spacing:.14em;font-size:.77em}h1{font-size:clamp(1.9em,4.2vw,3.3em);line-height:1.06;margin:.33em 0 .72em;letter-spacing:-.045em;font-weight:750;text-wrap:balance;display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden}.actions{display:flex;gap:1em;font-size:1em}.primary{background:white;color:#0e1420}.secondary{background:#ffffff20}.title{font-size:1.3em;letter-spacing:-.025em;margin:1.25em 0 .88em}section{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:1.45em 1.1em}section button{min-width:0;font-weight:650}.topic{aspect-ratio:1.96;display:flex;flex-direction:column;justify-content:space-between;align-items:flex-start;padding:1.08em;position:relative;overflow:hidden;isolation:isolate}.topic svg{width:2em;height:2em}.topic:after{content:"";border-radius:100%;width:9em;height:9em;border:1.75em solid #ffffff14;position:absolute;right:-3.6em;top:-3.4em;z-index:-1;box-shadow:0 0 0 1.75em #ffffff0a}.topic span{font-size:1.16em}section img{width:100%;aspect-ratio:16/9;object-fit:cover;border-radius:.62em;background:#17233b}.label{font-size:.92em;margin:.5em .22em;display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden}form{display:flex;gap:1em;align-items:center;margin:0 0 1.4em}form[hidden]{display:none}input{background:#202738;padding:.9em 1.2em;border-radius:.6em;flex:1;min-width:0}.focused{filter:brightness(1.11)}';
  function collect(){
    const cards=[],seen=new Set();
    const sel={youtube:'a[href*="/watch?"],a[href*="/shorts/"]',netflix:'a[href*="/watch/"],a[href*="/title/"]',prime:'a[href*="/detail/"]',disney:'a[href*="/browse/entity-"],a[href*="/video/"]'}[id];
    for(const a of document.querySelectorAll(sel)){
      if(cards.length===32)break;
      const href=a.href;if(!href)continue;
      let u;try{u=new URL(href)}catch{continue}
      if(u.protocol!=='https:'||!(u.hostname===host||u.hostname.endsWith('.'+host)))continue;
      const vid=id==='youtube'?(u.searchParams.get('v')||u.pathname.split('/shorts/')[1]):null;
      const ref=vid||href;if(seen.has(ref))continue;
      if(id==='youtube'&&(!vid||a.closest('ytd-ad-slot-renderer,ytd-promoted-video-renderer')))continue;
      const parent=a.closest('ytd-rich-item-renderer,ytd-video-renderer,yt-lockup-view-model,article,.title-card-container')||a;
      const img=parent.querySelector('ytd-thumbnail img,yt-thumbnail-view-model img,.yt-lockup-view-model__content-image img')||parent.querySelector('img');
      const src=img?.currentSrc||img?.src;
      const title=parent.querySelector('#video-title,[role=heading],h3,a[title]')?.textContent?.trim()||a.title||a.getAttribute('aria-label')||img?.alt;
      if(!title||!src?.startsWith('https://')||title.length<2)continue;
      cards.push({title:title.slice(0,140),src,href:vid?'https://www.youtube.com/watch?v='+encodeURIComponent(vid):href});seen.add(ref);
    }
    return cards
  }
  let cards=[],grid=null;
  window.krkorGridState=()=>grid?.stats();
  // On its first visit YouTube can refresh the document during initialization.
  // Keep an in-progress query across that refresh only, never across TV sessions.
  const draftKey='krkor-yt-draft';
  function draft(value){
    if(id!=='youtube')return;
    try{
      if(value===null){sessionStorage.removeItem(draftKey);return}
      sessionStorage.setItem(draftKey,JSON.stringify({value,path:route(),at:Date.now()}));
    }catch{}
  }
  function restoreDraft(){
    if(id!=='youtube')return;
    try{
      const saved=JSON.parse(sessionStorage.getItem(draftKey)||'null');
      if(!saved)return;
      if(saved.path!==route()||typeof saved.value!=='string'||Date.now()-saved.at>12000){draft(null);return}
      interacted=true;showSearch();
      const el=root.querySelector('input');el.value=saved.value;el.setSelectionRange(el.value.length,el.value.length)
    }catch{}
  }
  function select(el,bringIntoView=true){
    if(!el)return;
    root.querySelector('.focused')?.classList.remove('focused');
    focusId=el.dataset.cmd||'search-input';el.classList.add('focused');
    el.focus({preventScroll:true});
    const r=el.getBoundingClientRect();
    if(bringIntoView&&(r.bottom>innerHeight-15||r.top<innerWidth*.085))el.scrollIntoView({block:'center',behavior:'instant'});
  }
  function dismiss(){
    visible=false;clearTimeout(timer);
    grid?.stop();grid=null;
    if(hostEl)hostEl.hidden=true;
    document.documentElement.removeAttribute('data-tv-panel');
  }
  function showSearch(){
    if(id==='disney'){location.assign(searchUrl);return}
    const form=root.querySelector('form');form.hidden=false;grid?.measure();select(form.querySelector('input'));
    draft(form.querySelector('input').value)
  }
  function execute(cmd){
    if(!cmd)return;
    interacted=true;
    if(cmd==='home'){draft(null);returnHome();return}
    if(cmd==='search'){showSearch();return}
    if(cmd==='open'){
      const login=document.querySelector('a[href*="/login"],a[href*="/signin"],a[href*="/sign-in"]');
      if(login?.href&&new URL(login.href).hostname.endsWith('.'+host)){location.assign(login.href);return}
      bypass=true;dismiss();return
    }
    if(cmd==='results'){navigate(home);return}
    if(cmd.startsWith('go:')){const card=cards[Number(cmd.slice(3))];if(card){draft(null);navigate(card.href)}return}
    if(cmd.startsWith('topic:'))navigate(searchUrl+(id==='disney'?'?q=':'')+encodeURIComponent(topics[Number(cmd.slice(6))]));
  }
  // Build a small fixed set of elements directly. Provider titles and image
  // links are handled as text and URL attributes, never as executable HTML.
  function mount(tree) {
    const css=document.createElement('style');css.textContent=styles+
    '.land{position:absolute;inset:0;overflow:hidden}.land i{position:absolute;inset:0}.land .sky{background:radial-gradient(ellipse at 76% 71%,#ffcf9f60,transparent 42%),linear-gradient(135deg,#0b1d2c00 35%,var(--tint) 96%)}.land .moon{inset:15% 16% auto auto;border-radius:50%;width:15%;aspect-ratio:1;background:linear-gradient(#ecffff,#ffffffe0);box-shadow:0 0 6em #ffffff99,0 0 1.6em #a5e7ff66}.land .far{background:linear-gradient(to bottom right,#0e1a35 42%,var(--tint));opacity:.88;clip-path:polygon(0 75%,43% 51%,52% 61%,64% 30%,72% 58%,78% 49%,83% 54%,92% 24%,100% 41%,100% 100%,0 100%)}.land .near{background:#091324;clip-path:polygon(0 45%,46% 63%,58% 38%,65% 62%,72% 77%,85% 59%,96% 30%,100% 24%,100% 100%,0 100%)}.land .water{background:linear-gradient(to bottom,var(--tint),#071024);clip-path:polygon(0 77%,100% 77%,100% 100%,0 100%)}.land .wave{background:repeating-linear-gradient(0deg,#ffffff4a 0 1px,transparent 1px 5px);clip-path:polygon(76% 77%,81% 77%,93% 100%,66% 100%)}.land .close{background:#080f1a;clip-path:polygon(0 75%,41% 61%,58% 77%,72% 88%,51% 100%,100% 100%,100% 52%,89% 88%,100% 100%,0 100%)}.ytart{position:absolute;inset:0;perspective:32em;overflow:hidden}.ytart i{position:absolute;width:21%;height:49%;border-radius:1.65em;right:12%;top:25%;background:linear-gradient(140deg,#fe5b53,#ff133c 45%,#9e0026);box-shadow:inset 1px 2px 1px #ffffff70,0 .8em 3em #1b00179a;transform:rotate(-9deg) rotateY(-17deg);display:grid;place-items:center}.ytart i:nth-child(1){transform:translate(30%,-22%) rotate(17deg);background:linear-gradient(140deg,#912a63,#351c42)}.ytart i:nth-child(2){transform:translate(16%,-9%) rotate(4deg);background:linear-gradient(135deg,#ff9551,#c52b49)}.ytart b{width:28%;height:47%;background:white;clip-path:polygon(9% 0,99% 50%,9% 100%)}.cinema{position:absolute;inset:0;background:repeating-linear-gradient(105deg,transparent 0 4%,#980f24 4.3%,#fe1838 5%,#280716 5.3%,#610514 7%);mask-image:linear-gradient(90deg,transparent 25%,black 78%,transparent 115%)}.cinema i{font:11em/.95 Impact,Arial,sans-serif;position:absolute;top:15%;right:16%;color:#ff1835;transform:skewY(-4deg);text-shadow:-.05em .06em #700219,0 .08em .23em #200000}';
    root.replaceChildren(css);
    const stack=[root];
    const decode=str=>str.replace(/&(?:lt|gt|quot|#39|amp);/g,x=>({'&lt;':'<','&gt;':'>','&quot;':'"','&#39;':"'",'&amp;':'&'})[x]);
    const allowed=new Set('header button div main span i b em h1 h2 svg path input form img section'.split(' '));
    for(const match of tree.matchAll(/<[^>]+>|[^<]+/g)){
      const token=match[0],parent=stack[stack.length-1];
      if(!token.startsWith('<')){parent.append(document.createTextNode(decode(token)));continue}
      if(token.startsWith('</')){if(stack.length>1)stack.pop();continue}
      const tag=token.match(/^<([a-z0-9]+)/)?.[1];if(!allowed.has(tag))continue;
      const el=tag==='svg'||tag==='path'?document.createElementNS('http://www.w3.org/2000/svg',tag):document.createElement(tag);
      for(const a of token.matchAll(/\s+([\w-]+)(?:="([^"]*)")?/g)){
        if(/^(class|data-cmd|type|hidden|autocomplete|placeholder|aria-label|style|alt|src|d|viewBox|stroke|stroke-width|stroke-linecap|stroke-linejoin|fill)$/.test(a[1]))
          el.setAttribute(a[1],decode(a[2]||''));
      }
      parent.append(el);if(tag!=='input'&&tag!=='img'&&!token.endsWith('/>'))stack.push(el);
    }
  }
  function draw(reset=false){
    if(!visible||interacted&&!reset)return;
    const list=grid?grid.items:collect();
    const hash=list.map(v=>v.href).join('|');
    if(hash===lastEntries&&!reset)return;
    cards=list;lastEntries=hash;
    const first=cards[0],result=isResults();
    const colors=['#b42953,#651d58','#6c42d9,#36358a','#0e88ab,#124772','#198765,#075256','#ab542e,#843346','#2648a4,#264673','#6638a5,#402661','#a73e62,#682445'];
    const title=first?first.title:(result?'Search results':id==='youtube'?'What do you want to watch?':'Explore '+name);
    const art=id==='youtube'?'<div class="ytart"><i></i><i></i><i><b></b></i></div>':id==='netflix'?'<div class="cinema"><i>N</i></div>':'<div class="land"><i class="sky"></i><i class="moon"></i><i class="far"></i><i class="near"></i><i class="water"></i><i class="wave"></i><i class="close"></i></div>';
    const poster=(first?'<img class="poster" alt="" src="'+esc(first.src)+'">':art)+'<div class="fade"></div>';
    const mainAction=first?'go:0':id==='youtube'?'search':'open';
    const options=grid?'':cards.length>1?cards.map((card,i)=>'<button data-cmd="go:'+i+'"><img alt="" src="'+esc(card.src)+'"><span class="label">'+esc(card.title)+'</span></button>').join(''):topics.map((t,i)=>'<button class="topic" data-cmd="topic:'+i+'" style="background:linear-gradient(120deg,'+colors[i]+')">'+(id==='youtube'?glyph(shape[i]):glyph(['M4 5h16v14H4zM4 9h16m-11-4 3 4m3-4 3 4','M4 4h16v16H4zM9 8l7 4-7 4Z'][i%2]))+'<span>'+t+'</span></button>').join('');
    mount('<header><div class="logo">'+logos[id]+'</div><button data-cmd="search">'+search+'Search</button><button data-cmd="open">'+arrow+'Account & more</button><button data-cmd="home" class="return">'+homeIcon+'krkor</button></header><main><form hidden><input type="search" autocomplete="off" placeholder="Search '+name+'" aria-label="Search '+name+'"><button class="primary" type="submit">Search</button></form><div class="hero">'+poster+'<div class="intro"><div class="eyebrow">'+(result?name+' search':first?'Featured':name)+'</div><h1>'+esc(title)+'</h1><div class="actions"><button class="primary" data-cmd="'+mainAction+'">'+(first?play+'Watch now':id==='youtube'?search+'Search YouTube':play+'Continue')+'</button><button class="secondary" data-cmd="'+(result?'results':id==='youtube'&&!first?'topic:0':'search')+'">'+(result?homeIcon+'Home':id==='youtube'&&!first?glyph(shape[0])+'Music':search+'Search')+'</button></div></div></div><h2 class="title">'+(cards.length>1?(result?'Results':'Watch on '+name):'Explore by topic')+'</h2><section>'+options+'</section></main>');
    root.querySelector('input').oninput=e=>draft(e.target.value);
    root.querySelector('form').onsubmit=e=>{e.preventDefault();const q=root.querySelector('input').value.trim();if(q){draft(null);navigate(searchUrl+encodeURIComponent(q))}};
    if(grid){
      root.querySelector('.title').textContent='Results';
      grid.attach(root.querySelector('section'));
    }
    select(root.querySelector('.primary[data-cmd]'));
  }
  function show(){
    if(!document.documentElement)return;
    if(!hostEl){
      hostEl=document.createElement('div');root=hostEl.attachShadow({mode:'closed'});
      // Keep provider reset styles from making the TV surface transparent.
      for(const [property,value] of Object.entries({background:'#070b12',position:'fixed',inset:'0','z-index':'2147483630','overflow-y':'auto','overflow-x':'hidden','scrollbar-width':'none',cursor:'none'})){
        hostEl.style.setProperty(property,value,'important')
      }
      root.addEventListener('click',e=>{const b=e.target.closest('button');if(b?.dataset.cmd)execute(b.dataset.cmd)});
      root.addEventListener('pointermove',e=>{if((!e.movementX&&!e.movementY)||!root.querySelector('form')?.hidden)return;const b=e.target.closest('button[data-cmd]');if(b&&b!==root.activeElement){interacted=true;select(b,false)}});
      document.documentElement.append(hostEl);
    }
    document.documentElement.setAttribute('data-tv-panel','');
    hostEl.hidden=false;visible=true;interacted=false;bypass=false;
    hostEl.scrollTop=0;
    if(id==='youtube'&&isResults()&&window.krkorResults){
      grid=window.krkorResults(hostEl,root,select,()=>{if(visible&&!interacted)draw(true)});
    }
    try {draw(true)} catch(e){dismiss();console.error('TV layout:',e.message);return}
    restoreDraft();
    const pending=()=>id==='youtube'&&isResults()&&!cards.length;
    if(!pending())window.krkorYT?.ready();
    if(grid)return;
    let tries=0;const update=()=>{
      if(!visible||interacted||tries++>18)return;
      draw();if(!pending()||tries>12)window.krkorYT?.ready();
      timer=setTimeout(update,pending()?280:950)
    };
    timer=setTimeout(update,220)
  }
  const tvBack=()=>{
    if(document.fullscreenElement){document.exitFullscreen().catch(()=>{});return}
    if(visible){
      if(!root.querySelector('form').hidden){draft(null);root.querySelector('form').hidden=true;grid?.measure();select(root.querySelector('.primary[data-cmd]'));return}
      if(isResults())location.assign(home);else returnHome();return;
    }
    if(originOK&&(isHome()||isResults())){show();return}
    if(!originOK||/login|signin|sign-in|password|auth|account|signup/i.test(location.pathname)){returnHome();return}
    location.assign(home)
  };
  window.krkorTvActive=()=>visible;
  window.krkorTVBack=tvBack;
  window.krkorTVExpand=()=>{
    if(document.fullscreenElement){document.exitFullscreen();return}
    const video=document.querySelector('video');
    if(!visible&&video)video.requestFullscreen().catch(()=>{});
  };
  window.krkorTVText=text=>{
    if(!visible&&id==='youtube'&&(isHome()||isResults()))show();
    if(!visible)return;
    interacted=true;
    if(root.activeElement!==root.querySelector('input'))showSearch();
    if(typeof text==='string'&&id==='youtube'){
      const input=root.querySelector('input');input.focus();
      input.setRangeText(text,input.selectionStart,input.selectionEnd,'end');
      input.dispatchEvent(new Event('input',{bubbles:true}))
    }
  };
  window.addEventListener('keydown',e=>{
    if(e.key==='Escape'&&!document.fullscreenElement){e.stopImmediatePropagation();e.preventDefault();tvBack();return}
    if(!visible||e.ctrlKey||e.altKey||e.metaKey||e.isComposing)return;
    if(root.activeElement?.tagName==='INPUT'||!root.querySelector('form').hidden){
      if(e.key==='Enter'){e.stopImmediatePropagation();e.preventDefault();root.querySelector('form').requestSubmit()}
      return;
    }
    if(!['ArrowLeft','ArrowRight','ArrowUp','ArrowDown','Enter'].includes(e.key))return;
    e.preventDefault();e.stopImmediatePropagation();interacted=true;
    const active=root.activeElement||root.querySelector('.focused')||root.querySelector('.primary[data-cmd]');
    if(grid?.resume(active))return;
    if(e.key==='Enter'){active.click();return}
    if(grid?.move(e.key,active))return true;
    const r=active.getBoundingClientRect(),x=r.left+r.width/2,y=r.top+r.height/2;
    const dx={ArrowLeft:-1,ArrowRight:1}[e.key]||0,dy={ArrowDown:1,ArrowUp:-1}[e.key]||0;
    let score=Infinity,best;
    for(const el of root.querySelectorAll('button[data-cmd]')){
      if(el===active)continue;
      const rect=el.getBoundingClientRect(),vx=rect.left+rect.width/2-x,vy=rect.top+rect.height/2-y;
      const ahead=vx*dx+vy*dy, across=Math.abs(vx*dy+vy*dx);
      if(ahead<12)continue;
      const s=ahead+across*2.4;
      if(s<score){best=el;score=s}
    }
    if(best)select(best)
  },true);
  function page(){
    if(!originOK||!document.body||route()===session)return;
    session=route();dismiss();
    if(id==='disney'&&/\/search\/?$/.test(location.pathname)){
      const q=new URL(location.href).searchParams.get('q');
      if(topics.includes(q)){
        let attempts=0;
        const fill=()=>{const box=document.querySelector('input[type="search"]');if(box&&!box.value){
          Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(box,q);
          box.dispatchEvent(new Event('input',{bubbles:true}))
        }else if(!box&&attempts++<8)setTimeout(fill,450)};
        fill();
      }
    }
    if(!bypass&&(isHome()||isResults())&&!document.querySelector('input[type=password]'))show();
  }
  function enter(){
    const style=document.createElement('style');style.textContent='html[data-tv-panel]{scrollbar-width:none!important;overflow:hidden!important}html[data-tv-panel]::-webkit-scrollbar{display:none!important}';
    document.head?.append(style);page()
  }
  if(document.body)enter();else document.addEventListener('DOMContentLoaded',enter,{once:true});
  window.addEventListener('popstate',page);
  window.addEventListener('yt-navigate-finish',page);
})();
