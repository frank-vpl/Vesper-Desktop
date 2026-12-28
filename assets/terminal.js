// Static program. No server strings or command data enter executable source.
const init=await dioxus.recv(),root=document.getElementById(init.id);
const term=new Terminal({scrollback:10000,cursorBlink:true,fontSize:init.size,
 fontFamily:'"Cascadia Mono", Menlo, Consolas, "DejaVu Sans Mono", monospace',
 lineHeight:1.16,theme:init.theme,macOptionIsMeta:true});
const fit=new FitAddon.FitAddon(),search=new SearchAddon.SearchAddon();
term.loadAddon(fit);term.loadAddon(search);term.open(root);
let online=false,reading=false,disposed=false,frame,commands=[],enabled=init.autocomplete,timer;
const send=o=>{if(!disposed)dioxus.send(o)};
function resize(){
 if(!root.clientWidth||!root.clientHeight||disposed)return;
 fit.fit();
 if(online)send({type:"resize",cols:term.cols,rows:term.rows});
}
const watch=new ResizeObserver(()=>{cancelAnimationFrame(frame);frame=requestAnimationFrame(resize)});
watch.observe(root);
const hints=document.createElement('div');hints.className='hints';root.appendChild(hints);
// Only inspect text already echoed by the server at a visible prompt.
function prefix(){
 const b=term.buffer.active;
 if(!online||!enabled||reading||b.type!=="normal"||b.baseY!==b.viewportY)return "";
 const line=b.getLine(b.baseY+b.cursorY);
 if(!line||line.translateToString(true,b.cursorX).length)return "";
 const match=line.translateToString(true,0,b.cursorX).match(/^.{0,220}?[#$%❯➜>] +([A-Za-z0-9_./~][^\r\n]{1,160})$/u);
 return match?match[1]:"";
}
function suggest(){
 hints.replaceChildren();const p=prefix();if(!p)return;
 for(const cmd of [...new Set(commands)].filter(s=>s.startsWith(p)&&s.length>p.length).slice(0,3)){
  const button=document.createElement('button');button.textContent=cmd;
  button.onclick=()=>{if(prefix()===p)send({type:'input',data:cmd.slice(p.length)});hints.replaceChildren();term.focus()};
  hints.appendChild(button);
 }
}
term.onWriteParsed(()=>{hints.replaceChildren();clearTimeout(timer);if(enabled&&commands.length)timer=setTimeout(suggest,140)});
term.onData(data=>{if(online&&!reading)send({type:'input',data})});
term.onBinary(data=>{if(online&&!reading)send({type:'binary',data:btoa(data)})});
root.addEventListener('paste',e=>{
 e.stopImmediatePropagation();e.preventDefault();
 if(online&&!reading)send({type:'paste',data:e.clipboardData.getData("text/plain").slice(0,32769)});
},true);
root.addEventListener('wheel',e=>{
 if(e.ctrlKey||e.metaKey){e.stopImmediatePropagation();e.preventDefault();send({type:"zoom",delta:e.deltaY>0?-1:1})}
},{capture:true,passive:false});
function copy(){
 if(!term.hasSelection()){send({type:'copied',data:'0'});return}
 const tmp=document.createElement("textarea");tmp.value=term.getSelection();document.body.appendChild(tmp);
 tmp.select();let ok=false;try{ok=document.execCommand("copy")}catch(e){ok=false}tmp.remove();term.focus();
 send({type:'copied',data:ok?'1':'0'});
}
term.attachCustomKeyEventHandler(e=>{
 if(e.type==="keydown"&&(e.metaKey||e.ctrlKey&&e.shiftKey)&&e.code==="KeyC"){e.preventDefault();copy();return false}
 return !(reading||e.ctrlKey&&e.shiftKey&&["KeyN","KeyL","KeyK"].includes(e.code));
});
function clean(){
 if(disposed)return;
 disposed=true;clearTimeout(timer);watch.disconnect();observer.disconnect();cancelAnimationFrame(frame);term.dispose();
}
const observer=new MutationObserver(()=>{if(!root.isConnected)clean()});
observer.observe(document.body,{subtree:true,childList:true});resize();
try{
 while(!disposed){
 const m=await dioxus.recv();
 if(!m||m.type==="close")break;
 switch(m.type){
 case "connected": online=true;term.reset();resize();term.focus();break;
 case "history": commands=m.items;break;
 case "offline":online=false;commands=[];hints.replaceChildren();break;
 case "bytes":{
 const str=atob(m.data),out=new Uint8Array(str.length);
 for(let i=0;i<str.length;i++)out[i]=str.charCodeAt(i);
 await new Promise(resolve=>term.write(out,resolve));send({type:"ack"});break;
 }
 case "theme":enabled=m.autocomplete;if(!enabled)hints.replaceChildren();term.options.theme=m.theme;term.options.fontSize=m.size;resize();break;
 case "read":reading=m.value;hints.replaceChildren();term.options.disableStdin=reading;if(!reading)term.focus();break;
 case "find":if(m.data)search.findNext(m.data);else search.clearDecorations();break;
 case "copy":copy();break;
 case "top":term.scrollToTop();break;
 case "bottom":term.scrollToBottom();break;
 case "all":term.selectAll();break;
 case "clear":term.clear();break;
 case "focus":resize();term.focus();break;
 }
 }
}finally{clean()}

