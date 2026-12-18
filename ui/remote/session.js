"use strict";
const $ = id => document.getElementById(id);
const pad = $("pad"), sheet = $("sheet"), store = "krkor.remote";
const apps = {home:"Home", youtube:"YouTube", netflix:"Netflix", prime:"Prime Video", disney:"Disney+", local:"Local files", airplay:"AirPlay", browser:"Browser"};
let token="", info={}, online=false, pollTimer, revision=0, toastTimer, shownMessage="", panel="";
function save(value){
  revision++;
  token=value;
  try{if(value)localStorage.setItem(store,value);else localStorage.removeItem(store)}catch{}
}
function pairScreen(message=""){
  save("");
  clearTimeout(pollTimer);
  if(sheet.open)sheet.close();
  $("remote").hidden=true;
  $("pairing").hidden=false;
  $("pair-error").textContent=message;
  $("pin").value="";
  $("toast").hidden=true;
  info={}; online=false;
}
function notify(message){
  if(!message)return;
  if(sheet.open){$("error").textContent=message;$("error").hidden=false;return}
  clearTimeout(toastTimer);
  $("toast").textContent=message;
  $("toast").hidden=false;
  toastTimer=setTimeout(()=>$("toast").hidden=true,3600);
}
async function api(path,data){
  const secret=token, controller=new AbortController();
  const timeout=setTimeout(()=>controller.abort(),path==="/action"?(data?.action==='open'&&(data?.app==='vlc'||data?.app?.startsWith('android.'))?48000:12000):6000);
  try{
    const headers={};
    if(path!=="/pair")headers.Authorization="Bearer "+secret;
    if(data)headers["Content-Type"]="application/json";
    const res=await fetch(path,{cache:"no-store",headers,method:data?"POST":"GET",body:data?JSON.stringify(data):undefined,signal:controller.signal});
    const body=await res.json().catch(()=>({error:"The PC returned an unexpected response."}));
    if(secret!==token)throw new Error("Pairing changed.");
    if(secret && (res.status===401||res.status===403)){
      pairScreen("Enter the current PIN to reconnect.");
      throw new Error("Pairing expired.");
    }
    if(!res.ok||body.error)throw new Error(body.error||"Unable to complete the request.");
    return body;
  }catch(e){
    if(e.name==="AbortError"||e instanceof TypeError)throw new Error("Can’t reach krkor. Check your network and PC.");
    throw e;
  }finally{clearTimeout(timeout)}
}
function status(){
  $("status").classList.toggle("online",online && !!info.connected);
  $("app-name").textContent=!online?"Offline":info.connected?(info.appTitle||apps[info.app]||"Connected"):"Waiting for TV";
  $("connection").textContent=online?(info.connected?"Connected to "+location.host+".":"The remote is paired. Waiting for the TV window on your PC."):"Can’t reach "+location.host+". Make sure krkor is running and both devices are on the same network.";
  document.querySelectorAll(".apps button").forEach(b=>b.setAttribute("aria-current",String(online && (b.dataset.app||"local")===info.app)));
}
async function refresh(){
  clearTimeout(pollTimer);
  const rev=++revision;
  if(!token)return false;
  try{
    const requestEpoch=powerEpoch;
    const next=await api("/state");
    if(rev!==revision)return false;
    const changed=JSON.stringify(info.files)!==JSON.stringify(next.files);
    info=next;online=true;
    syncAppControls(info.app);
    if(!powerBusy && requestEpoch===powerEpoch)syncShutdown(Number(next.shutdown)||0);
    if(changed&&sheet.open&&panel==="file")drawFiles();
    if(info.message&&info.message!==shownMessage)notify(info.message);
    shownMessage=info.message;
    return true;
  }catch{if(rev===revision)online=false;return false}
  finally{
    if(rev===revision&&token){
      if(!info.files)info.files=[];
      status();
      if(!document.hidden)pollTimer=setTimeout(refresh,online?4000:6500);
    }
  }
}
function start(value){
  save(value);
  $("pairing").hidden=true;
  $("remote").hidden=false;
  $("app-name").textContent="Connecting…";
  refresh();
}
function getToken(){
  const hash=new URLSearchParams(location.hash.slice(1)).get("token");
  if(hash){history.replaceState(null,"",location.pathname+location.search);return hash}
  try{return localStorage.getItem(store)}catch{return null}
}
$("pin").oninput=e=>e.target.value=e.target.value.replace(/[^0-9]/g,"").slice(0,6);
$("pair-form").onsubmit=async e=>{
  e.preventDefault();
  const submit=e.currentTarget.querySelector("button");
  submit.disabled=true;
  $("pair-error").textContent="";
  try{
    const result=await api("/pair",{pin:$("pin").value});
    if(!result.token)throw new Error("Please check your PIN.");
    $("pin").blur(); $("pin").value="";
    start(result.token);
  }catch(error){$("pair-error").textContent=error.message}
  finally{submit.disabled=false}
};
document.addEventListener("visibilitychange",()=>{if(document.hidden)clearTimeout(pollTimer);else refresh()});
window.addEventListener("online",refresh);
window.addEventListener("offline",()=>{online=false;status()});
window.addEventListener("hashchange",()=>{const value=getToken();if(value)start(value)});
async function action(data){
  if(!token)return false;
  try{
    await api("/action",data);
    if(["file","open"].includes(data.action)||data.key==="back")refresh();
    return true;
  }catch(error){if(token)notify(error.message);return false}
}
