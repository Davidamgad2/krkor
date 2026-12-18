function syncAppControls(app){
  const remote=$("remote"),active=app==="browser";
  if(["youtube","netflix","prime","disney"].includes(app)){
    if(remote.dataset.service!==app)mode(false);
    remote.dataset.service=app;
  }else delete remote.dataset.service;
  if(info?.appTitle&&!["youtube","netflix","prime","disney"].includes(app)&&remote.dataset.storeApp!==app)mode(true);
  remote.dataset.storeApp=app;
  if(active && $("navigate").hidden)mode(true);
  $("navigate").hidden=!active;
  $("remote").classList.toggle("browsing",active);
}
$("navigate").onsubmit=async e=>{
  e.preventDefault();
  const address=$("address"),go=$("navigate").querySelector("button");
  const text=address.value.trim();
  if(!text||go.disabled||$("navigate").hidden)return;
  go.disabled=true;
  address.blur();
  if(await action({action:"navigate",text})){
    if(address.value.trim()===text)address.value="";
    mode(true);
  }
  go.disabled=false;
};
function mode(useTouch){
  pad.hidden=!useTouch;
  $("dial").hidden=useTouch;
  $("touch").setAttribute("aria-pressed",String(useTouch));
  $("buttons").setAttribute("aria-pressed",String(!useTouch));
}
$("touch").onclick=()=>mode(true);
$("buttons").onclick=()=>mode(false);
$("air-home").onclick=async()=>{if(await action({action:"open",app:"home"})&&panel==="air")sheet.close()};
document.querySelectorAll("[data-app]").forEach(btn=>btn.onclick=async()=>{
  const app=btn.dataset.app;
  if(app==="airplay"){
    show("air","AirPlay");
    $("receiver").textContent=info.name||"krkor";
    $("air-guide").hidden=info.airplay===false;
    $("air-note").textContent=info.airplay===false?"The AirPlay receiver is unavailable. Check the setup on your PC.":"Choose Home on this remote to end mirroring. Some streaming apps block AirPlay.";
    if(info.airplay===false||info.app==="airplay")return;
  }
  btn.disabled=true;
  const sent=await action({action:"open",app});
  btn.disabled=false;
  if(sent){
    mode(app==="browser");
    syncAppControls(app);
  }
});
document.querySelectorAll("[data-key]").forEach(btn=>{
  const key=btn.dataset.key;
  const press=()=>action({action:"key",key});
  let hold, repeated=false;
  btn.onclick=e=>{if(!repeated||!e.detail)press()};
  if(!["louder","quieter","up","down","left","right"].includes(key))return;
  btn.onpointerdown=e=>{
    if(!e.isPrimary)return;
    repeated=false;
    btn.setPointerCapture(e.pointerId);
    const tick=async()=>{
      repeated=true;
      if(await press()&&btn.hasPointerCapture(e.pointerId))hold=setTimeout(tick,115);
    };
    hold=setTimeout(tick,350);
  };
  btn.onlostpointercapture=()=>clearTimeout(hold);
});
