'use strict';
const $=id=>document.getElementById(id);
// Generate the fine detail in the original landscape once, at display resolution.
function landscape(){
 let seed=3823;
 const rand=()=>((seed=(1664525*seed+1013904223)>>>0)/4294967296);
 function mark(id,type,attrs){
  const node=document.createElementNS('http://www.w3.org/2000/svg',type);
  for(const key in attrs) node.setAttribute(key,attrs[key]);
  $(id).appendChild(node);
 }
 for(let i=0;i<330;i++){
  const cx=rand()*1600,cy=rand()*309;
  if(Math.hypot(cx-903,cy-287)>85) mark('stars','circle',{cx,cy,r:.25+rand()*1.25,opacity:.18+rand()*.68});
 }
 for(let i=0;i<159;i++){
  const y=440+rand()*115,x=693+rand()*425,w=rand()*(y-395)*.36;
  mark('ripples','line',{x1:x,y1:y,x2:x+w,y2:y,stroke:rand()>.43?'#ffdbbd':'#44457e','stroke-width':.48+rand()*1.7,opacity:.19+rand()*.52});
 }
 function pines(id,x1,y1,x2,y2,height){
  for(let x=x1;x<x2;){
   const y=y1+(y2-y1)*(x-x1)/(x2-x1);
   const scale=(.17+rand()**2)*height/100;
   mark(id,'use',{href:'#pine',transform:'translate('+x+' '+(y-88*scale)+') scale('+scale+')'});
   x+=1.4+rand()*height/11;
  }
 }
 pines('hills',517,391,689,461,35);pines('hills',689,461,823,481,15);
 pines('hills',1007,493,1102,475,26);pines('hills',1101,475,1240,385,49);
 pines('forest',358,450,622,480,130);pines('forest',618,476,842,568,76);
 pines('forest',934,565,1098,492,65);pines('forest',1097,492,1370,404,134);
}
landscape();
const dateFormat=new Intl.DateTimeFormat('en-US',{weekday:'short',month:'short',day:'numeric'});
const timeFormat=new Intl.DateTimeFormat('en-US',{hour:'numeric',minute:'2-digit'});
function tick(){
 const date=new Date();
 $('date').textContent=dateFormat.format(date);
 $('time').textContent=timeFormat.format(date);
}
tick();
setInterval(tick,10000);
let config={},lastQR='';
async function sync(){
 try {
  const r=await fetch('/tv-config',{cache:'no-store',signal:AbortSignal.timeout(3500)});
  if(!r.ok) throw Error();
  config=await r.json();
  const qr=config.qr||'';
  if(qr&&lastQR!==qr) $('qr').src=qr;
  lastQR=qr;
  $('qr').hidden=!qr;
  $('waiting').hidden=!!qr;
  $('waiting').textContent=config.url?'Open the address below in Safari':'Connect your PC to a local network';
  $('address').textContent=(config.url||'').replace(/^https?:\/\//,'').replace(/\/$/,'');
  $('pin').textContent=config.pin||'••••••';
  $('pair').classList.toggle('live',!!config.paired);
  $('pairText').textContent=config.paired?'Remote paired':'Scan for remote';
  $('receiver').textContent=config.name||'krkor';
  $('airpin').textContent=config.airpin!=null?String(config.airpin).padStart(4,'0'):'••••';
 }catch{
  $('pairText').textContent='Reconnecting…';
  $('pair').classList.remove('live');
 }
}
sync();
setInterval(sync,4000);
const video=$('video'),player=$('player'),mirror=$('mirroring');
const apps=[...document.querySelectorAll('.tile')];
let splashTimer;
function showLaunch(app){
 clearTimeout(splashTimer);
 const splash=$('splash');
 splash.hidden=true;
 if(!['youtube','prime','netflix','disney','browser'].includes(app)||!player.hidden||!mirror.hidden||countdown.open) return;
 const tile=apps.find(button=>button.dataset.app===app);
 const logo=tile?.querySelector('svg');
 if(!logo) return;
 splash.dataset.app=app;
 splash.setAttribute('aria-label','Opening '+(tile.getAttribute('aria-label')||'Browser'));
 $('splashMark').replaceChildren(logo.cloneNode(true));
 if(app==='browser') $('splashMark').append('Browser');
 splash.hidden=false;
 splashTimer=setTimeout(()=>showLaunch(''),12000);
}
let selected=0,objectURL='',busy=false,toastTimer,idleTimer;
