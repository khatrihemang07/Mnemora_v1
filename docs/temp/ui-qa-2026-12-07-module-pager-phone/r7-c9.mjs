import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
const SP='/private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/57a4c6c9-51af-4288-a978-98a4c7ffb3a6/scratchpad';
const S='10BD8H0UM50004X';
const label=process.argv[2]; const spec=process.argv[3]; const pre=+(process.argv[4]||0); const post=+(process.argv[5]||1500);
const adb=(...a)=>execFileSync('adb',['-s',S,...a],{maxBuffer:1e8}).toString();
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
const targets=await (await fetch('http://localhost:9222/json')).json();
const ws=new WebSocket(targets.find(x=>x.type==='page').webSocketDebuggerUrl); await new Promise(r=>ws.onopen=r);
let id=0; const pend=new Map();
ws.onmessage=m=>{const d=JSON.parse(m.data); if(d.id&&pend.has(d.id)){pend.get(d.id)(d);pend.delete(d.id)}};
const ev=(expr)=>new Promise(r=>{const i=++id;pend.set(i,r);ws.send(JSON.stringify({id:i,method:'Runtime.evaluate',params:{expression:expr,returnByValue:true}}))});
const ticks=()=>new Set(adb('shell','dumpsys','vibrator_manager').split('\n').filter(l=>l.includes('com.hemang.mnemora.sandbox')&&l.includes('played')&&/^\s*12-08/.test(l)).map(l=>l.trim()));
execFileSync('python3',[SP+'/gen.py',SP+'/gen_'+label+'.sh',spec]);
adb('push',SP+'/gen_'+label+'.sh','/sdcard/gen_run.sh');
await ev(`(()=>{ if(window.__m&&window.__m.obs){window.__m.obs.disconnect()} const m=window.__m={fr:[],long:[],e:[],add:[],rem:[],nav:[],po:null};
 try{new PerformanceObserver(l=>{for(const e of l.getEntries())m.long.push([e.startTime,e.duration])}).observe({entryTypes:['longtask']})}catch(e){}
 const cnt=()=>document.querySelectorAll('[data-pager-slot]').length;
 const trk=()=>document.querySelector('[data-pager-slot]')?.parentElement; m.lag=[];m.x=[];m.sx=[]; const xo=()=>{const k=trk();if(!k)return null;const t=getComputedStyle(k).transform;return t&&t!=='none'?+t.split(',')[4]:0};
 (function loop(t){m.fr.push(t);m.x.push([t,xo()]);requestAnimationFrame(loop)})(performance.now());
 addEventListener('pointerdown',e=>m.lag.push(['d',performance.now()-e.timeStamp,performance.now(),xo()]),true);
 let first=false; addEventListener('pointerdown',()=>first=true,true); addEventListener('pointermove',e=>{if(first){first=false;m.lag.push(['m',performance.now()-e.timeStamp,performance.now(),xo()])}},true);
 for(const k of ['pointerdown','pointerup','pointercancel'])addEventListener(k,e=>m.e.push([k.slice(7),performance.now(),cnt()]),true);
 if(!window.__hooked){window.__hooked=1;for(const k of ['pushState','replaceState']){const o=history[k].bind(history);history[k]=function(s,t,u){window.__m.nav.push([performance.now(),cnt(),String(u)]);return o(s,t,u)}}}
 const tr=document.querySelector('[data-pager-slot]').parentElement;
 m.obs=new MutationObserver(ms=>{for(const x of ms){for(const n of x.addedNodes)m.add.push([performance.now(),n.dataset?.pagerSlot,cnt()]);for(const n of x.removedNodes)m.rem.push([performance.now(),n.dataset?.pagerSlot,cnt()])}});
 m.obs.observe(tr,{childList:true});
 return 1})()`);
await sleep(pre);
const a=ticks();
adb('shell','sh','/sdcard/gen_run.sh');
await sleep(post);
const slots15=JSON.parse((await ev('JSON.stringify([location.pathname,document.querySelectorAll("[data-pager-slot]").length])')).result.result.value);
const b=ticks();
const m=JSON.parse((await ev('JSON.stringify(window.__m)')).result.result.value);
fs.writeFileSync(`${SP}/${label}.json`,JSON.stringify(m));

const SETTLE=330;
const downs=m.e.filter(x=>x[0]==='down'), ups=m.e.filter(x=>x[0]==='up'), canc=m.e.filter(x=>x[0]==='cancel');
const drags=[],settles=[];
for(const d of downs){const u=ups.find(x=>x[1]>d[1]); const c=canc.find(x=>x[1]>d[1]); const end=Math.min(u?u[1]:Infinity,c?c[1]:Infinity); const e=isFinite(end)?end:d[1]+200; drags.push([d[1],e]); settles.push([e,e+SETTLE]);}
const inR=(rs,t,dur=0)=>rs.some(w=>t<=w[1]&&t+dur>=w[0]);
const cls=(l)=>inR(drags,l[0],l[1])?'drag':inR(settles,l[0],l[1])?'settle':'idle';
const lc={drag:[],settle:[],idle:[]}; for(const l of m.long)lc[cls(l)].push(Math.round(l[1]));
const gaps=[]; for(let i=1;i<m.fr.length;i++)gaps.push([m.fr[i],m.fr[i]-m.fr[i-1]]);
const gd=gaps.filter(g=>inR(drags,g[0])).map(g=>g[1]).sort((x,y)=>x-y);
const gs=gaps.filter(g=>inR(settles,g[0])&&!inR(drags,g[0])).map(g=>g[1]).sort((x,y)=>x-y);
const q=(a,p)=>a.length?Math.round(a[Math.min(a.length-1,Math.floor(a.length*p))]):0;
const mt=(a)=>({drag:a.filter(x=>inR(drags,x[0])).length,settle:a.filter(x=>!inR(drags,x[0])&&inR(settles,x[0])).length,idle:a.filter(x=>!inR(drags,x[0])&&!inR(settles,x[0])).length});
const out={label,spec,path:slots15[0],slotsEnd:slots15[1],downs:downs.length,commits:m.nav.length,cancels:canc.length,
 long:lc,gapDragMax:q(gd,1),gapDragP95:q(gd,.95),gapSettleMax:q(gs,1),slotsAtDown:downs.map(d=>d[2]),
 mounts:mt(m.add),mountsSettleAt:m.add.filter(x=>!inR(drags,x[0])&&inR(settles,x[0])).map(x=>{const s=settles.find(s=>x[0]>=s[0]&&x[0]<=s[1]);return Math.round(x[0]-s[0])}),
 ticks:[...b].filter(x=>!a.has(x)).length};
out.lagDown=m.lag.filter(x=>x[0]==='d').map(x=>Math.round(x[1]));out.lagMove=m.lag.filter(x=>x[0]==='m').map(x=>Math.round(x[1]));
// catch: x just before down vs first frame after first move
out.catchJump=m.lag.filter(x=>x[0]==='d').map(d=>{const before=[...m.x].reverse().find(f=>f[0]<=d[2]);const mv=m.lag.find(x=>x[0]==='m'&&x[2]>d[2]);const after=m.x.find(f=>f[0]>(mv?mv[2]:d[2]));return before&&after&&before[1]!==null&&after[1]!==null?Math.round(after[1]-before[1]):null});
out.settleAtDown=m.lag.filter(x=>x[0]==='d').map(d=>{const s=ups.filter(u=>u[1]<d[2]).pop();return s?Math.round(d[2]-s[1]):null});
console.log(JSON.stringify(out));
ws.close();
