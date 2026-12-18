function airplay(){
 home();
 sync();
 $('home').inert=true;
 mirror.hidden=false;
 $('dismiss').focus({preventScroll:true});
}
async function sendAction(payload){
 try {
  const response=await fetch('/tv-action',{
   method:'POST',headers:{'Content-Type':'application/json'},
   body:JSON.stringify(payload),signal:AbortSignal.timeout(20000)
  });
  const result=await response.json();
  if(!result.ok||result.error) toast(result.error||'Unable to complete that action.',7000);
  else return true;
 }catch{toast('Couldn’t reach krkor. Check that the player is running.')}
}
async function launch(app){
 if(busy) return;
 if(app==='store')return window.storeUI.show();
 if(app==='files') return openFile();
 busy=true;
 try{await sendAction({action:'open',app})}
 finally{busy=false}
}
function closeMirror(){
 home();
 sendAction({action:'open',app:'home'});
}
function key(k){
 if(window.storeUI?.route(k))return;
 if(countdown.open){
  if(k==='back'||k==='enter') cancelShutdown();
  return;
 }
 if(k==='fullscreen') return sendAction({action:'window',mode:'fullscreen'});
 if(!mirror.hidden){
  if(['enter','back','home'].includes(k)) closeMirror();
  return;
 }
 if(k==='back'||k==='home') return home();
 if(!player.hidden){
  showControls();
  if(k==='play'||k==='enter') video.paused?play():video.pause();
  if(['prev','next','left','right'].includes(k)&&Number.isFinite(video.duration)){
   const delta=k==='prev'||k==='left'?-10:10;
   video.currentTime=Math.max(0,Math.min(video.duration,video.currentTime+delta));
   toast((delta>0?'+':'−')+'10 seconds',850);
  }
  if(k==='up'||k==='down'||k==='mute'){
   if(k==='mute') video.muted=!video.muted;
   else {
    video.muted=false;
    video.volume=Math.max(0,Math.min(1,video.volume+(k==='up' ? .05 : -.05)));
   }
   toast(video.muted?'Muted':'Volume '+Math.round(video.volume*100)+'%',950);
  }
  return;
 }
 if(['left','prev','up'].includes(k)) select(selected-1,true);
 if(['right','next','down'].includes(k)) select(selected+1,true);
 if(k==='enter') apps[selected].click();
}
apps.forEach((app,i)=>{
 app.addEventListener('pointermove',()=>{if(selected!==i) select(i)});
 app.addEventListener('click',()=>{select(i);launch(app.dataset.app)});
 app.addEventListener('focus',()=>select(i));
});
select(0);
$('file').addEventListener('change',()=>{
 const f=$('file').files[0];
 if(f) playLocal(f,f.name);
});
$('back').onclick=home;
$('dismiss').onclick=closeMirror;
$('expand').onclick=()=>key('fullscreen');
$('quit').onclick=()=>sendAction({action:'window',mode:'close'});
mirror.addEventListener('click',e=>{if(e.target===mirror)closeMirror()});
player.addEventListener('pointermove',showControls);
for(const name of ['play','pause','ended']) video.addEventListener(name,showControls);
video.addEventListener('error',()=>{
 if(!player.hidden) toast('Unable to play this file. Try an MP4 with H.264 video and AAC audio.',7000);
});
const keyMap={ArrowUp:'up',ArrowDown:'down',ArrowLeft:'left',ArrowRight:'right',Enter:'enter',Escape:'back',Backspace:'back',' ':'play',MediaPlayPause:'play',MediaTrackPrevious:'prev',MediaTrackNext:'next',m:'mute',f:'fullscreen',F11:'fullscreen',Home:'home'};
window.addEventListener('keydown',event=>{
 if(countdown.open){
  if(['Escape','Backspace','Enter',' '].includes(event.key)){
   event.preventDefault();
   if(!event.repeat) cancelShutdown();
  }
  return;
 }
 if(event.altKey||event.ctrlKey||event.metaKey||!Object.hasOwn(keyMap,event.key)) return;
 if(event.target.closest('.window,.back')&&['Enter',' '].includes(event.key)) return;
 event.preventDefault();
 if(event.repeat&&!event.key.startsWith('Arrow'))return;
 key(event.key===' '&&player.hidden?'enter':keyMap[event.key]);
},true);
window.krkor={key,openFile,home,playLocal,airplay,shutdown,launch:showLaunch};
