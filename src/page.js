(() => {
  const hideCursor=()=>{
    const sheet=document.createElement('style');
    sheet.textContent='html,body,*,*::before,*::after{cursor:none!important}';
    (document.head||document.documentElement)?.append(sheet);
  };
  if(document.documentElement)hideCursor();else document.addEventListener('DOMContentLoaded',hideCursor,{once:true});
  if (window !== window.top) return;
  window.krkorPlay=key=>{
    const media=Array.from(document.querySelectorAll('video,audio')).sort((a,b)=>(b.clientWidth*b.clientHeight)-(a.clientWidth*a.clientHeight))[0];
    if(!media)return;
    if(key==='play'){if(media.paused)media.play().catch(()=>{});else media.pause()}
    else media.currentTime=Math.max(0,Math.min(media.duration||Infinity,media.currentTime+(key==='prev'?-10:10)));
  };
  window.addEventListener('keydown',e=>{
    if(e.key==='Escape'&&!document.fullscreenElement&&!window.krkorService)location.href='https://krkor.invalid/toolbar'
  });
})();
