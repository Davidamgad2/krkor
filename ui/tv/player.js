function toast(message,ms=4500){
 clearTimeout(toastTimer);
 $('toast').textContent=message;
 $('toast').hidden=false;
 toastTimer=setTimeout(()=>$('toast').hidden=true,ms);
}
function select(i,focus=false){
 selected=(i+apps.length)%apps.length;
 apps.forEach((el,index)=>{
  el.classList.toggle('selected',index===selected);
  el.tabIndex=index===selected?0:-1;
 });
 if(focus) apps[selected].focus({preventScroll:true});
}
function home(){
 window.storeUI?.close();
 showLaunch('');
 clearTimeout(idleTimer);
 $('allowPlay').hidden=true;
 $('toast').hidden=true;
 mirror.hidden=player.hidden=true;
 $('home').inert=false;
 if(video.hasAttribute('src')){
  video.pause();
  video.removeAttribute('src');
  video.load();
 }
 if(objectURL) URL.revokeObjectURL(objectURL);
 objectURL='';
 select(selected,true);
}
function showControls(){
 player.classList.remove('idle');
 clearTimeout(idleTimer);
 if(!video.paused) idleTimer=setTimeout(()=>player.classList.add('idle'),3000);
}
function play(){
 const src=video.src;
 video.play().catch(error=>{
  if(player.hidden||error.name==='AbortError'||src!==video.src) return;
  if(error.name==='NotAllowedError'){
   $('allowPlay').hidden=false;
   if(!video.muted){
    video.muted=true;
    video.play().catch(()=>{});
   }
  }else toast('Unable to play this file. Try an MP4 with H.264 video and AAC audio.',7000);
 });
}
$('allowPlay').onclick=()=>{
 $('allowPlay').hidden=true;
 video.muted=false;
 play();
};
function playLocal(url,title){
 home();
 if(url instanceof Blob) url=objectURL=URL.createObjectURL(url);
 $('home').inert=true;
 $('title').textContent=title||'Local file';
 player.hidden=false;
 video.muted=false;
 video.src=url;
 video.focus({preventScroll:true});
 showControls();
 play();
}
function openFile(){
 $('file').value='';
 $('file').click();
}
