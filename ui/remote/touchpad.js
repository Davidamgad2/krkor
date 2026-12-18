// One authenticated input stream. Coalesce movement by display frame, not by network round-trip.
let dx=0,dy=0,scroll=0,busy=false,click=false,gesture=null;
let padSocket=null,socketToken="",nextConnect=0,framePending=false,padPong=0;
function connectPad(){
  if(document.hidden||!token){
    padSocket?.close();padSocket=null;
    return;
  }
  if(padSocket&&socketToken!==token){padSocket.close();padSocket=null;nextConnect=0}
  if(padSocket||Date.now()<nextConnect)return;
  nextConnect=Date.now()+2200;
  try{
    const ws=new WebSocket((location.protocol==="https:"?"wss://":"ws://")+location.host+"/pad",["krkor-pad","key-"+token]);
    padSocket=ws;socketToken=token;
    ws.onopen=()=>{padPong=Date.now();drain()};
    ws.onmessage=()=>padPong=Date.now();
    ws.onclose=()=>{if(padSocket===ws)padSocket=null};
    ws.onerror=()=>ws.close();
  }catch{padSocket=null}
}
setInterval(()=>{
  connectPad();
  if(padSocket?.readyState===1){
    if(Date.now()-padPong>25000){padSocket.close();padSocket=null}
    else padSocket.send("ping")
  }
},8500);
document.addEventListener("visibilitychange",connectPad);
setTimeout(connectPad,800);
function drain(){
  if(busy||!token||framePending)return;
  framePending=true;
  requestAnimationFrame(flushPad)
}
function flushPad(){
  framePending=false;
  if(busy||!token)return;
  connectPad();
  const live=padSocket?.readyState===1;
  if(live&&padSocket.bufferedAmount>650){drain();return}
  const take=n=>Math.sign(n)*Math.min(320,Math.abs(Math.trunc(n)));
  let command;
  if(Math.abs(dx)>=1||Math.abs(dy)>=1){
    command={action:"pointer",dx:take(dx),dy:take(dy)};dx-=command.dx;dy-=command.dy;
  }else if(Math.abs(scroll)>=1){
    command={action:"scroll",dy:take(scroll)};scroll-=command.dy;
  }else if(click){command={action:"click"};click=false}
  if(!command)return;
  if(live){
    try{
      padSocket.send(JSON.stringify(command));
      if(Math.abs(dx)>=1||Math.abs(dy)>=1||Math.abs(scroll)>=1||click)drain();
      return
    }catch{padSocket.close();padSocket=null}
  }
  busy=true;
  action(command).then(ok=>{
    busy=false;
    if(!ok){dx=dy=scroll=0;click=false}
    drain();
  });
}
function point(touches){
  const a=touches[0], b=touches[1]||a;
  return {x:(a.clientX+b.clientX)/2,y:(a.clientY+b.clientY)/2};
}
function feedback(p){
  const r=pad.getBoundingClientRect();
  pad.style.setProperty("--x",p.x-r.left+"px");
  pad.style.setProperty("--y",p.y-r.top+"px");
}
pad.addEventListener("touchstart",e=>{
  // Reveal the click location as soon as a finger lands, even before it moves.
  if(e.touches.length===1){
    connectPad();
    const hover={action:"pointer",dx:0,dy:0};
    if(padSocket?.readyState===1)padSocket.send(JSON.stringify(hover));
    else if(info&&(info.appTitle||info.app==="browser"))void action(hover);
  }
  e.preventDefault();
  const p=point(e.touches);
  gesture={p,time:performance.now(),travel:0,multi:e.touches.length>1};
  feedback(p);
  pad.classList.add("pressed");
},{passive:false});
pad.addEventListener("touchmove",e=>{
  e.preventDefault();
  if(!gesture)return;
  const p=point(e.touches),x=p.x-gesture.p.x,y=p.y-gesture.p.y,len=Math.hypot(x,y);
  feedback(p);
  gesture.p=p;
  gesture.travel+=len;
  if(gesture.multi){
    if(e.touches.length>=2)scroll-=y*2.7;
  }else if(gesture.travel>=3){
    const gain=1.04+3.25*(1-Math.exp(-len/9));
    dx+=x*gain;dy+=y*gain;
  }
  drain();
},{passive:false});
function endGesture(e){
  if(e.touches.length)return;
  if(e.type==="touchend"&&gesture&&!gesture.multi&&gesture.travel<6&&performance.now()-gesture.time<380){click=true;drain()}
  gesture=null;
  pad.classList.remove("pressed");
}
pad.addEventListener("touchend",endGesture);
pad.addEventListener("touchcancel",endGesture);
pad.oncontextmenu=e=>e.preventDefault();
