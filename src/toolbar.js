(() => {
  let bar, timer;
  const $ = id => bar.shadowRoot.getElementById(id);
  const call=async data => {
    const r=await fetch('/tv-action',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(data)});
    const result=await r.json();
    if(result.error&&bar&&!bar.hidden){$('hint').textContent=result.error;setTimeout(()=>$('hint').textContent='',3000)}
    return result;
  };
  async function state(){
    if(!bar||bar.hidden)return;
    try{
      const info=await call({action:'info'});
      if(!info.url)return;
      if(bar.shadowRoot.activeElement!==$('url'))$('url').value=info.url;
      $('shield').classList.toggle('on',info.shield);
      $('count').textContent=info.shield ? info.blocked+' blocked' : 'Shield off';
      $('shield').title=info.shield?'Disable ad blocking and reload':'Enable ad blocking and reload';
      $('url').title=info.url;
    }catch{}
  }
  function create(){
    bar=document.createElement('div');
    bar.style.cssText='position:fixed;left:0;top:0;width:100%;height:56px;z-index:2147483647;';
    const host=bar.attachShadow({mode:'open'});
    host.innerHTML='<style>'+
      '*{box-sizing:border-box;cursor:none!important}nav{height:56px;background:#0c1427;color:white;box-shadow:0 2px 10px #0004;display:flex;align-items:center;gap:7px;padding:0 14px;font:600 15px system-ui}button,input{background:#16233c;color:#ecf4ff;border:1px solid #273751;border-radius:10px;font:inherit;height:37px;padding:0 11px;min-width:34px}button{cursor:none!important;display:flex;align-items:center;justify-content:center;gap:7px}button:hover,button:focus-visible{background:#2a3960}#home{background:none;font-size:20px;font-weight:800;border:0;padding:0 12px 0 2px;letter-spacing:-.7px}#home img{height:21px;width:auto;display:block;pointer-events:none}#service{padding:0 10px}form{flex:1;min-width:30px}input{width:100%;background:#081121;font-weight:400;outline-color:#68dafa}input:focus{outline:2px solid #68dafa}.on{color:#7de7cb!important;background:#133538}#shield{color:#ffd39d;padding:0 12px;font-size:13px}#hint{color:#ffa99a;font-size:13px}svg{width:19px;height:19px;stroke:currentColor;stroke-width:1.9;stroke-linecap:round;stroke-linejoin:round;fill:none}@media(max-width:910px){#service,#count{display:none}}</style>'+
      '<nav><button id=home title="Return home">krkor</button><button data-key=back title=Back>←</button><button data-key=forward title=Forward>→</button><button data-key=reload title=Reload>⟳</button><span id=service></span><form><input id=url aria-label="Search or enter an address" placeholder="Search or enter an address" autocomplete=off spellcheck=false></form><span id=hint></span><button id=shield data-key=shield><svg viewBox="0 0 24 24"><path d="M12 2l8 3v6c0 5-4 9-8 11-4-2-8-6-8-11V5Z M8.5 12l2.5 2.5 5-5"/></svg><span id=count>Shield</span></button><button data-key=fullscreen title="Hide toolbar. Use the remote’s fullscreen button to bring it back.">⛶</button></nav>';
    const brand = document.querySelector('.brand img');
    if (brand) host.getElementById('home').replaceChildren(brand.cloneNode());
    document.body.appendChild(bar);
    $('home').onclick=()=>call({action:'open',app:'home'});
    $('url').onfocus=()=> $('url').select();
    host.querySelector('form').onsubmit=e=>{e.preventDefault();const text=$('url').value;$('url').blur();call({action:'navigate',text})};
    host.querySelectorAll('button[data-key]').forEach(b=>b.onclick=()=>call({action:'key',key:b.dataset.key}).then(state));
  }
  window.krkorBar={
    show(app,title){
      if(!bar)create();
      $('service').textContent=title||({prime:'Prime Video',netflix:'Netflix',youtube:'YouTube',disney:'Disney+',browser:'Browser'})[app];
      const web=app==='browser';
      $('url').hidden=!web;
      bar.shadowRoot.querySelector('[data-key=forward]').hidden=!web;
      $('service').style.color=({youtube:'#ff7679',netflix:'#ff6868',prime:'#78dfff',disney:'#afa8ff'})[app]||'#d4ddff';
      $('url').value='';bar.hidden=false;
      clearInterval(timer);timer=setInterval(state,1150);state();
    },
    hide(){if(bar)bar.hidden=true;clearInterval(timer)}
  }
})();
