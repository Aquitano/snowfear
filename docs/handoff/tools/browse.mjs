// Opens a built HTML in a real browser without a window, about 2 to 5 frames a second, so everything takes long.
// usage: bun browse.mjs <absolute html> <picture prefix> wait:14 shot tap:e hold:e:3 click:640:360 move:x:y press:x:y[:right] release:x:y[:right] down:w up:w fps ...
import {spawn} from "node:child_process"; import {writeFileSync,mkdtempSync} from "node:fs";
const [html,out,...plan]=process.argv.slice(2);
const dir=mkdtempSync("/tmp/snowfear-browse-");
const p=spawn("/home/dev/.t3/tools/chrome-headless-shell/linux64/159.0.8154.112/chrome-headless-shell",["--remote-debugging-port=0","--use-angle=swiftshader","--enable-unsafe-swiftshader","--ignore-gpu-blocklist","--mute-audio","--window-size=1280,720","--user-data-dir="+dir,"about:blank"]);
const ws=await new Promise((r,j)=>{let b="";p.stderr.on("data",d=>{b+=d;const m=b.match(/ws:\/\/127[^\s]+/);if(m)r(m[0])});setTimeout(()=>j(b),15000)});
const port=new URL(ws).port; const t=(await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find(t=>t.type=="page");
const s=new WebSocket(t.webSocketDebuggerUrl); await new Promise(r=>s.onopen=r);
let id=0; const w={}; const logs=[]; s.onmessage=e=>{const m=JSON.parse(e.data); if(m.id&&w[m.id]){w[m.id](m.result??m.error);delete w[m.id]} if(m.method=="Runtime.consoleAPICalled")logs.push(m.params.type+": "+m.params.args.map(a=>a.value??a.description).join(" ").slice(0,300)); if(m.method=="Runtime.exceptionThrown")logs.push("EXCEPTION "+JSON.stringify(m.params.exceptionDetails).slice(0,400))};
const c=(method,params={})=>new Promise(r=>{w[++id]=r;s.send(JSON.stringify({id,method,params}))});
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
await c("Runtime.enable");await c("Page.enable");await c("Emulation.setDeviceMetricsOverride",{width:1280,height:720,deviceScaleFactor:1,mobile:false});
const t0=Date.now(); await c("Page.navigate",{url:"file://"+html});
const kc=k=>({key:k.length==1?k:k,code:k.length==1?(/[0-9]/.test(k)?"Digit"+k:"Key"+k.toUpperCase()):k,windowsVirtualKeyCode:k==" "?32:k=="Tab"?9:k=="Escape"?27:k=="Enter"?13:k.toUpperCase().charCodeAt(0)});
const fix=k=>k=="Space"?{key:" ",code:"Space",windowsVirtualKeyCode:32}:kc(k);
let shot=0; for(const a of plan){const [op,x,y]=a.split(":");
 if(op=="wait")await sleep(+x*1000); else if(op=="tap"){await c("Input.dispatchKeyEvent",{type:"keyDown",...fix(x)});await sleep(120);await c("Input.dispatchKeyEvent",{type:"keyUp",...fix(x)})}
 else if(op=="hold"){await c("Input.dispatchKeyEvent",{type:"keyDown",...fix(x)});await sleep(+y*1000);await c("Input.dispatchKeyEvent",{type:"keyUp",...fix(x)})}
 else if(op=="click"){for(const type of["mouseMoved","mousePressed","mouseReleased"]){await c("Input.dispatchMouseEvent",{type,x:+x,y:+y,button:"left",clickCount:1});await sleep(80)}}
 else if(op=="press"||op=="release"){const right=a.endsWith(":right");await c("Input.dispatchMouseEvent",{type:"mouseMoved",x:+x,y:+y,button:"none",buttons:op=="release"?(right?2:1):0});await sleep(80);await c("Input.dispatchMouseEvent",{type:op=="press"?"mousePressed":"mouseReleased",x:+x,y:+y,button:right?"right":"left",buttons:op=="press"?(right?2:1):0,clickCount:1})}
 else if(op=="down")await c("Input.dispatchKeyEvent",{type:"keyDown",...fix(x)}); else if(op=="up")await c("Input.dispatchKeyEvent",{type:"keyUp",...fix(x)});
 else if(op=="move")await c("Input.dispatchMouseEvent",{type:"mouseMoved",x:+x,y:+y});
 else if(op=="shot"){const r=await c("Page.captureScreenshot",{format:"png"});writeFileSync(`${out}-${String(++shot).padStart(2,"0")}.png`,Buffer.from(r.data,"base64"))}
 else if(op=="fps"){const r=await c("Runtime.evaluate",{awaitPromise:true,returnByValue:true,expression:"new Promise(r=>{let n=0,t=performance.now();const f=()=>{n++;performance.now()-t>3000?r(n/3):requestAnimationFrame(f)};f()})"});console.log("fps",r.result?.value)}}
console.log("s",(Date.now()-t0)/1000); console.log(logs.slice(0,15).join("\n")||"no console output"); s.close(); p.kill(); (await import("node:fs")).rmSync(dir,{recursive:true,force:true,maxRetries:5,retryDelay:200});
