let powerUntil=0,powerBusy=false,powerEpoch=0,powerTick;
function paintShutdown(){
  const seconds=Math.max(0,Math.ceil((powerUntil-Date.now())/1000));
  const pending=powerUntil>0;
  $("power").classList.toggle("pending",pending);
  $("power").querySelector("svg").style.display=pending?"none":"";
  $("power").setAttribute("aria-label",pending?"View scheduled PC shutdown":"PC power options");
  $("power-time").hidden=!pending;
  $("power-time").textContent=seconds+"s";
  $("power-confirm").hidden=pending;
  $("power-counting").hidden=!pending;
  $("countdown").textContent=seconds+"s";
  $("power-message").textContent=seconds?"The PC will turn off and disconnect this remote.":"The cancellation window has ended.";
  $("cancel-shutdown").disabled=powerBusy||!seconds;
  if(panel==="power")$("sheet-title").textContent=pending?"PC shutdown scheduled":"Shut down PC?";
  if(!seconds)clearInterval(powerTick);
}
function syncShutdown(seconds){
  const wasPending=powerUntil>0;
  if(seconds>0){
    const deadline=Date.now()+seconds*1000;
    powerUntil=wasPending?Math.min(powerUntil,deadline):deadline;
    if(!wasPending){
      show("power","PC shutdown scheduled");
      powerTick=setInterval(paintShutdown,250);
    }
  }else if(wasPending){
    powerUntil=0;
    if(panel==="power" && sheet.open)sheet.close();
  }
  paintShutdown();
}
$("power").onclick=()=>{
  show("power",powerUntil?"PC shutdown scheduled":"Shut down PC?");
  paintShutdown();
  if(!powerUntil)$("keep-on").focus();
};
$("keep-on").onclick=()=>sheet.close();
$("shut-down").onclick=async()=>{
  if(powerBusy||powerUntil||!sheet.open||panel!=="power")return;
  powerBusy=true;
  powerEpoch++;
  $("shut-down").disabled=true;
  const sent=await action({action:"shutdown",confirm:"SHUT DOWN PC"});
  powerBusy=false;
  powerEpoch++;
  $("shut-down").disabled=false;
  if(sent)syncShutdown(30);
  refresh();
};
$("cancel-shutdown").onclick=async()=>{
  if(powerBusy||!powerUntil||!sheet.open||panel!=="power")return;
  powerBusy=true;
  powerEpoch++;
  $("cancel-shutdown").disabled=true;
  const sent=await action({action:"cancelShutdown"});
  powerBusy=false;
  powerEpoch++;
  if(sent){
    syncShutdown(0);
    notify("Shutdown canceled");
  }else paintShutdown();
  refresh();
};
