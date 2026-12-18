const countdown=$('shutdown');
let cancelling=false;
function shutdown(seconds){
 if(seconds!=null)window.storeUI?.close();
 if(!(Number(seconds)>0)){
  if(countdown.open) countdown.close();
  return;
 }
 $('seconds').textContent=Math.ceil(Number(seconds))+'s';
 if(countdown.open) return;
 if(document.fullscreenElement) document.exitFullscreen().catch(()=>{});
 countdown.showModal();
 $('cancelShutdown').focus({preventScroll:true});
}
async function cancelShutdown(){
 if(!countdown.open||cancelling) return;
 cancelling=true;
 try{
  if(await sendAction({action:'cancelShutdown'})) shutdown(0);
  else $('offDescription').textContent='Couldn’t cancel. Try again or use the remote.';
 }finally{cancelling=false}
}
$('cancelShutdown').onclick=cancelShutdown;
countdown.addEventListener('cancel',event=>{event.preventDefault();cancelShutdown()});
countdown.addEventListener('close',()=>{$('offDescription').textContent='Save your work before Windows shuts down.'});
