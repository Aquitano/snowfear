// Plays a built HTML in a real browser without a window. It stays open between calls, so one can look
// at a picture and then decide what to do next.
//   CHROME=<chrome-headless-shell> OUT=<folder> FONTCONFIG_FILE=<fonts.conf> bun live.mjs <absolute html> 9301 &
//   curl -s -m 57 localhost:9301 -d 'tap:enter frames:12 tap:esc shot:a'
// frames:N is N tenths of a second of the game, however slow the machine is. walk:ds:14 walks one tile
// every 2.7: ds is +x, wa is -x, as is +y, wd is -y. Pictures go to OUT/shots. Others: tap move click
// rclick press release hold holdf down up wait fps quit. One call has to stay under 20 s for each step.
// gate stops the clock of the page, film:N:name:E then plays N frames of a 60th of a second each, takes
// a picture of every Eth and tells how long the program worked on each, and ungate lets it run again.
// profile starts to watch where its time goes, profiled:name writes that to OUT/name.cpuprofile.
// It draws on the graphics card and stops when it cannot. `curl localhost:9301 -d card` says which one.
// Chrome dies at once on a machine without fonts. A fonts.conf that names assets/fonts helps.
import {spawn} from "node:child_process"; import {tmpdir} from "node:os"; import {mkdtempSync,rmSync} from "node:fs";
const [html,port,w="1280",h="720"]=process.argv.slice(2); const S=process.env.OUT??tmpdir();
const dir=mkdtempSync(S+"/chrome-");
const p=spawn(process.env.CHROME,["--remote-debugging-port=0","--headless=new","--use-angle="+({win32:"d3d11",darwin:"metal"}[process.platform]??"vulkan"),"--enable-gpu","--ignore-gpu-blocklist","--mute-audio","--autoplay-policy=no-user-gesture-required",`--window-size=${w},${h}`,"--user-data-dir="+dir,"about:blank"]);
const ws=await new Promise((r,j)=>{let b="";p.stderr.on("data",d=>{b+=d;const m=b.match(/ws:\/\/127[^\s]+/);if(m)r(m[0])});setTimeout(()=>j(b),15000)});
const t=(await (await fetch(`http://127.0.0.1:${new URL(ws).port}/json`)).json()).find(t=>t.type=="page");
const s=new WebSocket(t.webSocketDebuggerUrl); await new Promise(r=>s.onopen=r);
let id=0; const wait={}; let logs=[];
s.onclose=()=>{console.log("page closed");process.exit(1)}; s.onmessage=e=>{const m=JSON.parse(e.data); if(m.id&&wait[m.id]){wait[m.id](m.result??m.error);delete wait[m.id]} if(m.method=="Runtime.consoleAPICalled")logs.push(m.params.type+": "+m.params.args.map(a=>a.value??a.description).join(" ").slice(0,300)); if(m.method=="Runtime.exceptionThrown")logs.push("EXCEPTION "+JSON.stringify(m.params.exceptionDetails).slice(0,400))};
const c=(method,params={})=>new Promise(r=>{const n=++id;wait[n]=r;s.send(JSON.stringify({id:n,method,params}));setTimeout(()=>{if(wait[n]){delete wait[n];logs.push("TIMEOUT "+method);r({})}},20000)});
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
await c("Runtime.enable");await c("Page.enable");await c("Emulation.setDeviceMetricsOverride",{width:+w,height:+h,deviceScaleFactor:1,mobile:false});
await c("Page.navigate",{url:"file://"+html});
const special={space:[" ","Space",32],tab:["Tab","Tab",9],esc:["Escape","Escape",27],enter:["Enter","Enter",13]};
const key=k=>{const x=special[k]; return x?{key:x[0],code:x[1],windowsVirtualKeyCode:x[2]}:{key:k,code:/[0-9]/.test(k)?"Digit"+k:"Key"+k.toUpperCase(),windowsVirtualKeyCode:k.toUpperCase().charCodeAt(0)}};
let held=0;
const mouse=(type,x,y,button="none")=>c("Input.dispatchMouseEvent",{type,x:+x,y:+y,button,buttons:held,clickCount:type=="mouseMoved"?0:1});
const frames=n=>c("Runtime.evaluate",{awaitPromise:true,expression:`new Promise(r=>{let left=${n}*0.1,k=0,t=performance.now();const f=()=>{const u=performance.now();left-=Math.min((u-t)/1000,0.1);t=u;(++k>=2&&left<=0.02)?r():requestAnimationFrame(f)};requestAnimationFrame(f)})`});
const down=async(x,y,right)=>{await mouse("mouseMoved",x,y);await frames(2);held|=right?2:1;await mouse("mousePressed",x,y,right?"right":"left")};
const up=async(x,y,right)=>{held&=right?~2:~1;await mouse("mouseReleased",x,y,right?"right":"left")};
const run=async a=>{const [op,x,y,z]=a.split(":");
 if(op=="wait")await sleep(x*1000);
 else if(op=="frames")await frames(+x);
 else if(op=="down")await c("Input.dispatchKeyEvent",{type:"keyDown",...key(x)});
 else if(op=="up")await c("Input.dispatchKeyEvent",{type:"keyUp",...key(x)});
 else if(op=="tap"){await c("Input.dispatchKeyEvent",{type:"keyDown",...key(x)});await frames(2);await c("Input.dispatchKeyEvent",{type:"keyUp",...key(x)});await frames(1)}
 else if(op=="walk"){for(const k of x)await c("Input.dispatchKeyEvent",{type:"keyDown",...key(k)});await frames(+y);for(const k of x)await c("Input.dispatchKeyEvent",{type:"keyUp",...key(k)});await frames(1)}
 else if(op=="holdf"){await down(x,y);await frames(+z);await up(x,y);await frames(1)}
 else if(op=="move")await mouse("mouseMoved",x,y);
 else if(op=="click"){await down(x,y);await frames(2);await up(x,y);await frames(1)}
 else if(op=="rclick"){await down(x,y,1);await frames(2);await up(x,y,1);await frames(1)}
 else if(op=="press")await down(x,y); else if(op=="release")await up(x,y);
 else if(op=="hold"){await down(x,y);await sleep(z*1000);await up(x,y)}
 else if(op=="shot"){const r=await c("Page.captureScreenshot",{format:"png"});await Bun.write(`${S}/shots/${x}.png`,Buffer.from(r.data,"base64"))}
 else if(op=="gate")await c("Runtime.evaluate",{expression:`(()=>{if(window.G)return;const P=Performance.prototype,now=P.now,raf=window.requestAnimationFrame;const G=window.G={now,raf,t:performance.now(),q:[]};
   P.now=function(){return G.t};window.requestAnimationFrame=f=>{G.q.push(f);return G.q.length};
   G.step=()=>{G.t+=1000/60;const q=G.q;G.q=[];const a=now.call(performance);for(const f of q)f(G.t);return now.call(performance)-a};
   G.off=()=>{P.now=now;window.requestAnimationFrame=raf;delete window.G;for(const f of G.q)raf.call(window,f)}})()`});
 else if(op=="film"){const took=[];for(let i=0;i<+x;i++){const r=await c("Runtime.evaluate",{returnByValue:true,awaitPromise:true,expression:"new Promise(r=>{const a=G.now.call(performance);G.step();const c=new MessageChannel();let k=0;c.port1.onmessage=()=>++k<4?c.port2.postMessage(0):r(G.now.call(performance)-a);c.port2.postMessage(0)})"});took.push(Math.round(r.result?.value??-1));if(z&&i%z==0)await run(`shot:${y}${String(i).padStart(3,"0")}`)}return took.join(" ")}
 else if(op=="profile"){await c("Profiler.enable");await c("Profiler.setSamplingInterval",{interval:500});await c("Profiler.start")}
 else if(op=="profiled"){const r=await c("Profiler.stop");await Bun.write(`${S}/${x}.cpuprofile`,JSON.stringify(r.profile))}
 else if(op=="ungate")await c("Runtime.evaluate",{expression:"G.off()"});
 else if(op=="fps"){const r=await c("Runtime.evaluate",{awaitPromise:true,returnByValue:true,expression:"new Promise(r=>{let n=0,t=performance.now();const f=()=>{n++;performance.now()-t>2000?r(n/2):requestAnimationFrame(f)};f()})"});return "fps "+r.result?.value}
 else if(op=="card"){const r=await c("Runtime.evaluate",{returnByValue:true,expression:"(()=>{const g=document.createElement('canvas').getContext('webgl2');const i=g?.getExtension('WEBGL_debug_renderer_info');return i?g.getParameter(i.UNMASKED_RENDERER_WEBGL):'none'})()"});return "card "+r.result?.value}
 else if(op=="quit"){setTimeout(()=>{p.kill();setTimeout(()=>{rmSync(dir,{recursive:true,force:true});process.exit()},300)},50);return "bye"}
 else return "? "+a};
Bun.serve({port:+port,hostname:"127.0.0.1",idleTimeout:255,async fetch(q){const out=[];for(const a of (await q.text()).trim().split(/\s+/)){const r=await run(a);if(r)out.push(r)}out.push(...logs);logs=[];return new Response(out.join("\n")+"\n")}});
const card=await run("card");console.log(card);if(/swiftshader|llvmpipe|basic render|card none/i.test(card)){console.log("This draws on the processor.");p.kill();process.exit(1)}
console.log("ready");
