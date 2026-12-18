function show(kind,title){
  panel=kind;
  sheet.querySelectorAll("section").forEach(s=>s.hidden=s.id!==kind+"-sheet");
  $("error").hidden=true;
  $("sheet-title").textContent=title;
  if(!sheet.open)sheet.showModal();
  sheet.scrollTop=0;
}
$("close").onclick=()=>sheet.close();
sheet.addEventListener("click",e=>{if(e.target===sheet && e.clientY<sheet.getBoundingClientRect().top)sheet.close()});
sheet.onclose=()=>{$("typed").value="";panel=""};
function viewport(){
  const v=window.visualViewport;
  if(!v)return;
  sheet.style.setProperty("--lift",Math.max(0,window.innerHeight-v.height-v.offsetTop)+"px");
  sheet.style.setProperty("--room",Math.floor(v.height*.94)+"px");
}
window.visualViewport?.addEventListener("resize",viewport);
viewport();
$("status").onclick=()=>{status();show("connection","Connection")};
$("refresh").onclick=async()=>{if(await refresh())sheet.close();else if(token)notify("Unable to reach krkor. Try again in a moment.")};
$("unpair").onclick=()=>pairScreen();
$("type-button").onclick=()=>{show("type","Type on TV");$("typed").focus()};
$("type-form").onsubmit=async e=>{
  e.preventDefault();
  const btn=e.currentTarget.querySelector("button");
  btn.disabled=true;
  if(await action({action:"text",text:$("typed").value})&&panel==="type")sheet.close();
  btn.disabled=false;
};
function drawFiles(){
  const files=info.files||[], list=$("filelist"), filter=$("filter");
  filter.hidden=files.length<8;
  const term=filter.hidden?"":filter.value.toLowerCase().trim();
  const visible=files.filter(f=>f.title.toLowerCase().includes(term));
  list.replaceChildren();
  if(!visible.length){
    const p=document.createElement("p");
    p.textContent=files.length?"No matching files.":"Add files to the Media folder on your PC.";
    list.append(p);
  }
  for(const f of visible){
    const button=document.createElement("button");
    button.className="secondary";
    button.append($("files").querySelector("svg").cloneNode(true),document.createTextNode(f.title));
    button.onclick=async()=>{if(await action({action:"file",id:f.id})&&panel==="file")sheet.close()};
    list.append(button);
  }
}
$("filter").oninput=drawFiles;
$("files").onclick=()=>{$("filter").value="";drawFiles();show("file","Local files");refresh()};
