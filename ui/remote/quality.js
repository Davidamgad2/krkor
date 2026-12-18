(()=>{
  const modes=document.getElementById('touch').parentElement;
  const quality=document.createElement('button');
  quality.type='button';quality.id='videoQuality';quality.textContent='Quality';
  quality.setAttribute('aria-label','Choose YouTube video quality on the TV');
  modes.append(quality);
  quality.addEventListener('click',()=>{
    document.getElementById('buttons').click();
    action({action:'key',key:'quality'})
  });
  function update(){modes.classList.toggle('youtube-controls',info?.app==='youtube')}
  update();setInterval(update,600);
})();
