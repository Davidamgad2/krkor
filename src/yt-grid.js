// YouTube's results page owns pagination. Keep only plain metadata in this
// index and reuse the same set of TV buttons as the user moves between rows.
(() => {
  if(window!==window.top||location.hostname!=='www.youtube.com')return;
  window.krkorResults=(host,root,select,firstPaint)=>{
    const items=[],seen=new Set(),pool=new Map(),dirty=new Set();
    const selector='a[href*="/watch?"],a[href*="/shorts/"]';
    const wrappers='ytd-video-renderer,ytd-rich-item-renderer,yt-lockup-view-model,ytm-video-with-context-renderer,ytd-reel-item-renderer';
    const query=new URLSearchParams(location.search).get('search_query')||'';
    const columns=4;
    let section,status,observer,sizing,frame,scanTimer,retryTimer,loadTimer,delayTimer;
    let stopped=false,busy=false,ended=false,retry=false,focusAfterLoad=null,searchRoot=null;
    let pitch=0,w=0,h=0,gap=0,offset=0,firstRow=0,lastRow=0,painted='';
    const rows=()=>Math.ceil(items.length/columns);
    function add(a){
      const href=a.getAttribute('href');
      if(!href)return;
      const id=href.match(/(?:[?&]v=|\/shorts\/)([a-zA-Z0-9_-]{11})(?:[?&#/]|$)/)?.[1];
      if(!id||seen.has(id))return;
      const box=a.closest(wrappers)||a;
      if(box.closest('ytd-ad-slot-renderer,ytd-promoted-video-renderer,ytd-promoted-sparkles-web-renderer'))return;
      const img=box.querySelector('ytd-thumbnail img, yt-thumbnail-view-model img, a#thumbnail img, .yt-lockup-view-model__content-image img, img.yt-core-image')||box.querySelector('img');
      // Off-screen thumbnails are often populated only after YouTube scrolls.
      // Index the video in provider order now and fetch its poster on mount.
      const src=[img?.currentSrc,img?.src,img?.dataset?.src,img?.dataset?.thumb].find(s=>s?.startsWith('https://'))
        ||'https://i.ytimg.com/vi/'+id+'/hqdefault.jpg';
      const title=(box.querySelector('#video-title, .yt-lockup-metadata-view-model__title, [role=heading],h3')?.textContent||a.title||a.getAttribute('aria-label')||img?.alt||'').trim();
      if(!title||!src)return;
      seen.add(id);
      items.push({id,title:title.slice(0,160),src,href:'https://www.youtube.com/watch?v='+id});
    }
    function scan(n){
      if(!n||n.nodeType!==1)return;
      if(n.matches(selector))add(n);
      if(n.childElementCount)n.querySelectorAll(selector).forEach(add);
    }
    function fullScan(){
      searchRoot=document.querySelector('ytd-search')||document.querySelector('ytm-search')||document.body;
      scan(searchRoot);
      if(!items.length&&searchRoot!==document.body)scan(document.body);
    }
    function schedule(){
      if(!frame&&!stopped)frame=requestAnimationFrame(render);
    }
    function measure(){
      if(!section||stopped)return;
      const rect=section.getBoundingClientRect();
      const unit=parseFloat(getComputedStyle(host).fontSize)||18;
      offset=host.scrollTop+rect.top;
      gap=unit*1.1;w=(rect.width-gap*(columns-1))/columns;
      h=Math.max(1,w*9/16+unit*3.15);
      pitch=h+unit*1.15;
      schedule();
    }
    function card(){
      const b=document.createElement('button'),img=document.createElement('img'),title=document.createElement('span');
      b.type='button';b.style.cssText='position:absolute;display:flex;flex-direction:column;align-items:stretch;justify-content:flex-start;contain:layout;left:0;top:0';
      img.alt='';img.decoding='async';img.draggable=false;title.className='label';
      b.append(img,title);return b
    }
    const message=text=>{if(status&&status.textContent!==text)status.textContent=text};
    function render(){
      frame=0;
      if(stopped||!section||!pitch)return;
      const n=rows(),top=host.scrollTop-offset;
      const start=Math.max(0,Math.floor(top/pitch));
      firstRow=Math.max(0,start-2);
      lastRow=Math.min(n,Math.max(2,Math.ceil((top+host.clientHeight)/pitch)+2));
      const height=pitch*n;
      section.style.height=Math.ceil(height+Math.max(48,gap*3))+'px';
      status.style.top=Math.ceil(height)+'px';
      const lo=firstRow*columns,hi=Math.min(items.length,lastRow*columns);
      const key=lo+':'+hi+':'+w+':'+pitch;
      if(key!==painted){
      painted=key;
      const free=[];
      for(const [i,el] of pool){
        if(i>=lo&&i<hi)continue;
        pool.delete(i);el.classList.remove('focused');free.push(el);
      }
      for(let i=lo;i<hi;i++){
        let b=pool.get(i);
        if(!b){
          b=free.pop()||card();
          const item=items[i];
          b.dataset.cmd='go:'+i;b.dataset.index=String(i);
          b.firstChild.src=item.src;b.lastChild.textContent=item.title;
          b.setAttribute('aria-label',item.title);
          if(!b.isConnected)section.append(b);
          pool.set(i,b);
        }
        b.style.width=w+'px';b.style.height=h+'px';
        b.style.top=Math.floor(i/columns)*pitch+'px';b.style.left=(i%columns)*(w+gap)+'px';
      }
      free.forEach(el=>el.remove());
      }
      if(ended)message(items.length?'End of results':'No videos found for this search.');
      else if(retry)message('Load more videos');
      else message(busy||!n?'Loading videos…':'');
      if(status.disabled===retry)status.disabled=!retry;
      if(!busy&&!ended&&!retry&&n&&top+host.clientHeight>=height-pitch*2)requestMore();
    }
    function go(i){
      if(i<0||i>=items.length||!pitch)return;
      if(!pool.has(i)){
        host.scrollTop=Math.max(0,offset+Math.floor(i/columns)*pitch-host.clientHeight*.35);
        render()
      }
      const el=pool.get(i);
      if(el)select(el);
    }
    function append(previous){
      if(items.length===previous)return;
      busy=false;retry=false;ended=false;clearTimeout(retryTimer);clearTimeout(loadTimer);
      if(!previous){
        firstPaint();
        window.krkorYT?.ready();
      }
      schedule();
      if(focusAfterLoad&&items.length>focusAfterLoad.index){
        const {index,from}=focusAfterLoad;focusAfterLoad=null;
        if(root.activeElement===from)requestAnimationFrame(()=>go(index));
      }
    }
    function collectDirty(){
      scanTimer=0;if(stopped)return;
      const before=items.length;
      if(!items.length||dirty.size>120)fullScan();
      else for(const n of dirty)if(n.isConnected)scan(n);
      dirty.clear();append(before)
    }
    function mutations(batch){
      if(stopped)return;
      for(const m of batch){
        if(m.type==='attributes'){
          if(m.target.tagName!=='IMG'&&m.target.tagName!=='A')continue;
          const parent=m.target.closest(wrappers);
          if(parent)dirty.add(parent);
          continue;
        }
        for(const n of m.addedNodes){
          if(n.nodeType!==1)continue;
          if(n.matches('style,script,link,svg,path'))continue;
          dirty.add(n.closest(wrappers)||n)
        }
      }
      if(dirty.size&&!scanTimer)scanTimer=setTimeout(collectDirty,95)
    }
    function advance(){
      // Drive the actual continuation sentinel, not a guessed page number.
      // This scrolls the document underneath the fixed TV layer independently.
      const rootEl=document.querySelector('ytd-search')||searchRoot||document.body;
      const markers=rootEl.querySelectorAll('ytd-continuation-item-renderer,ytm-continuation-item-renderer');
      const end=Array.from(markers).reverse().find(x=>x.getBoundingClientRect().height);
      const target=document.scrollingElement;
      const max=target.scrollHeight-target.clientHeight;
      if(end)end.scrollIntoView({block:'end',behavior:'instant'});
      else if(max>0)target.scrollTop=max;
      if(max>0&&target.scrollTop>=max-2)target.scrollTop=Math.max(0,max-42);
      requestAnimationFrame(()=>{
        if(stopped||!busy)return;
        if(end?.isConnected)end.scrollIntoView({block:'center',behavior:'instant'});
        else target.scrollTop=target.scrollHeight;
        window.dispatchEvent(new Event('scroll'));
      });
      return !!end
    }
    function requestMore(force=false){
      if(stopped||busy||(!force&&(ended||retry)))return;
      busy=true;retry=false;ended=false;status.disabled=true;message('Loading videos…');
      const before=items.length;
      const step=attempt=>{
        if(stopped||!busy)return;
        // Normal continuation batches arrive through the observer. Only
        // recheck the whole document if the provider replaced its container.
        if(attempt===3||!searchRoot?.isConnected){
          fullScan();if(items.length>before){append(before);return}
        }
        const marker=advance();
        if(attempt<3){retryTimer=setTimeout(()=>step(attempt+1),[900,1700,2600][attempt]);return}
        busy=false;
        const bottom=document.scrollingElement;
        ended=!marker&&bottom.scrollTop+bottom.clientHeight>=bottom.scrollHeight-4;
        retry=!ended;
        if(ended)focusAfterLoad=null;
        window.krkorYT?.ready();
        schedule()
      };
      loadTimer=setTimeout(()=>step(0),60)
    }
    function attach(el){
      section=el;section.replaceChildren();pool.clear();painted='';
      section.style.cssText='position:relative;display:block;min-height:3em;overflow:visible';
      status=document.createElement('button');status.type='button';status.disabled=true;
      status.style.cssText='position:absolute;left:0;right:0;width:100%;text-align:center;padding:.6em;color:#c6d3ea';
      status.onclick=()=>requestMore(true);section.append(status);
      host.addEventListener('scroll',schedule,{passive:true});
      if(!sizing){sizing=new ResizeObserver(measure);sizing.observe(host);}
      measure();
      if(!observer){
        observer=new MutationObserver(mutations);
        observer.observe(document.querySelector('ytd-search')||document.body,{subtree:true,childList:true,attributes:true,attributeFilter:['href','src','data-src']});
        if(!items.length)delayTimer=setTimeout(()=>{if(!items.length)requestMore()},1400);
      }
    }
    function resume(active){
      if(!section||!items.length||!pitch||host.scrollTop<offset)return false;
      const r=active?.getBoundingClientRect();
      if(r&&r.bottom>innerWidth*.085&&r.top<innerHeight-20)return false;
      const row=Math.floor((host.scrollTop+host.clientHeight*.42-offset)/pitch);
      go(Math.min(items.length-1,Math.max(0,row*columns)));return true
    }
    function move(key,active){
      if(!key.startsWith('Arrow')||!items.length)return false;
      if(!active?.hasAttribute('data-index')) {
        if(key==='ArrowDown'&&active?.closest('.actions')){go(0);return true}
        return false
      }
      focusAfterLoad=null;
      const i=Number(active.dataset.index);
      if(key==='ArrowUp'&&i<columns)return false;
      const dest=i+({ArrowDown:columns,ArrowUp:-columns,ArrowLeft:-1,ArrowRight:1}[key]||0);
      if(dest<0)return true;
      if(dest<items.length){go(dest);return true}
      if(i<items.length-1&&Math.floor(i/columns)<rows()-1){go(items.length-1);return true}
      if(!ended){focusAfterLoad={index:dest,from:active};if(!busy)requestMore(true)}
      return true
    }
    function stop(){
      stopped=true;observer?.disconnect();sizing?.disconnect();host.removeEventListener('scroll',schedule);
      [scanTimer,loadTimer,retryTimer,delayTimer].forEach(clearTimeout);
      cancelAnimationFrame(frame);pool.clear();dirty.clear()
    }
    fullScan();
    return {items,attach,move,stop,measure,resume,stats:()=>({total:items.length,rendered:pool.size,busy,ended,retry,focus:root.activeElement?.dataset?.index,query})}
  }
})();
