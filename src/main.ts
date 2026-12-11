import {invoke, isTauri} from '@tauri-apps/api/core';
import {listen} from '@tauri-apps/api/event';
import {clamp,contains,pixelBounds,rect,screenPoint,validRgbaFrame,restoreSelection,type Point,type Rect} from './selection.ts';
import {applyLanguage, translate, type InterfaceLanguage} from './i18n.ts';
import './style.css';

const native = isTauri();
const root = document.querySelector<HTMLElement>('#capture')!;
const icon = (shape:string) => '<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round">'+shape+'</svg>';
const glyph: Record<string,string> = {
 cursor:'<path d="m4 4 15 8-7 1-3 7z"/>', pen:'<path d="m14 6 4 4M4 20l4-.8L20 7a2 2 0 0 0-3-3L5 16z"/>',
 arrow:'<path d="M4 20 20 4M10 4h10v10"/>', line:'<path d="M4 20 20 4"/>', box:'<rect x="4" y="5" width="16" height="14" rx="1.5"/>',
 oval:'<ellipse cx="12" cy="12" rx="8" ry="7"/>', text:'<path d="M5 7V5h14v2M12 5v14m-3 0h6"/>',
 pixel:'<path d="M5 5h3v3H5zm6 0h3v3h-3zm6 0h2v3h-2zM5 11h3v3H5zm6 0h3v3h-3zm6 0h2v3h-2zM5 17h3v2H5zm6 0h3v2h-3zm6 0h2v2h-2z"/>',
 undo:'<path d="M8 5 3 10l5 5m-5-5h11a6 6 0 0 1 6 6v2"/>',
 redo:'<path d="m16 5 5 5-5 5m5-5H10a6 6 0 0 0-6 6v2"/>', copy:'<rect x="8" y="8" width="11" height="12" rx="2"/><path d="M15 5a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2"/>',
 pin:'<g transform="rotate(35 12 12)"><path d="M8 3h8l-1 6 3 3v2H6v-2l3-3zM12 14v7"/></g>',
 save:'<path d="M12 3v12m-4-4 4 4 4-4M4 17v3h16v-3"/>',
 close:'<path d="m6 6 12 12m0-12L6 18"/>',
 ocr:'<path d="M8 4H4v4m12-4h4v4M4 16v4h4m12-4v4h-4M8 8h8m-4 0v8"/>',
};
type Tool = 'cursor'|'pen'|'arrow'|'line'|'box'|'oval'|'text'|'pixel';
type Mark = {tool:Exclude<Tool,'cursor'>;points:Point[];color:string;text?:string};
const tools: Array<[Tool,string]> = [['cursor','Seçim'],['pen','Kalem'],['arrow','Ok'],['line','Çizgi'],['box','Dikdörtgen'],['oval','Elips'],['text','Metin'],['pixel','Pikselleştir']];
const button = (id:string,label:string, word=false) => '<button type="button" data-action="'+id+'" title="'+label+'" aria-label="'+label+'">'+icon(glyph[id])+(word?'<span>'+label+'</span>':'')+'</button>';
root.innerHTML = '<canvas id="frame" aria-hidden="true"></canvas><div id="shade" aria-hidden="true"></div><canvas id="marks" aria-hidden="true"></canvas><div id="hit"></div><div id="selection" hidden></div>'+
 '<div id="tip"><div id="mode" role="group" aria-label="Yakalama modu"><button id="mode-area" type="button" aria-pressed="true">Alan</button><button id="mode-window" type="button" aria-pressed="false">Pencere</button></div><span id="mode-hint">Sürükleyerek başla</span><kbd title="İptal">Esc</kbd></div>'+
 '<div id="measure" hidden></div><div id="bar" role="toolbar" aria-label="Yakalama araçları" hidden>'+
 tools.map(([id,label])=>button(id,label)).join('')+'<label id="colour" title="Çizim rengi"><input type="color" aria-label="Çizim rengi" value="#f05a67"></label><i></i>'+
 button('undo','Geri al')+button('redo','Yinele')+'<i></i>'+button('ocr','Metni al',true)+button('pin','Ekrana sabitle')+button('save','Kaydet',true)+button('copy','Kopyala',true)+button('close','Kapat')+'</div>'+
 '<output id="notice" aria-live="polite"></output>';
const $ = <T extends HTMLElement>(id:string) => document.getElementById(id) as T;
const frame=$<HTMLCanvasElement>('frame'), overlay=$<HTMLCanvasElement>('marks'), hit=$('hit'), sel=$('selection');
const bar=$('bar'), measure=$('measure'), tip=$('tip'), notice=$('notice'), shade=$('shade');
const context=overlay.getContext('2d')!;
const raster=frame.getContext('2d',{alpha:false})!;
const color=root.querySelector<HTMLInputElement>('input[type=color]')!;
let width=0,height=0,active:Rect|null=null,anchor:Point|null=null,move:{original:Rect;at:Point}|null=null;
type Grip={h:-1|0|1;v:-1|0|1};
let resize:(Grip & {original:Rect})|null=null;
let pointer:Point|null=null;
let tool:Tool='cursor',draft:Mark|null=null,marks:Mark[]=[], redo:Mark[]=[];
let ready=false, working=false, notification=0;
type WindowSnapshot={display:Rect;windows:Rect[];pointer:[number,number]|null};
let serial=0, pickingWindow=false, remembered=false, hovered:Rect|null=null;
let candidates:Rect[]|null=null, candidateRequest:Promise<void>|null=null, pickerFailed=false;
const modeArea=$<HTMLButtonElement>('mode-area'),modeWindow=$<HTMLButtonElement>('mode-window'),modeHint=$('mode-hint');
let editing:HTMLInputElement|null=null;
let refreshId=0, marksVisible=false;
type CaptureOptions = {copyOnSelect:boolean; saveFormat:'png'|'jpeg'; jpegQuality:number};
const defaultOptions:CaptureOptions={copyOnSelect:false,saveFormat:'png',jpegQuality:90};
let copyOnSelect=false;
type FrameInfo={serial:number;width:number;height:number;copyOnSelect:boolean;interfaceLanguage:InterfaceLanguage;selectionKey:string|null;windowMode:boolean};
let language:InterfaceLanguage='turkish', selectionKey:string|null=null;
const storageKey='capture:last-selection:v1';
const t=(text:string)=>translate(language,text);
applyLanguage(language,document);
function rememberArea(){
 if(!selectionKey||!active||active.w<5||active.h<5)return;
 try { localStorage.setItem(storageKey, JSON.stringify({key:selectionKey,width,height,area:pixelBounds(active,width,height)})); }
 catch { /* Selection stays usable when storage is unavailable. */ }
}

function imagePoint(e:PointerEvent) {
 // The capture frame fills the viewport (#frame in style.css).
 return screenPoint({x:e.clientX,y:e.clientY},{x:0,y:0,w:innerWidth,h:innerHeight},{w:width,h:height});
}
function viewPoint(p:Point) {return {x:p.x*innerWidth/width,y:p.y*innerHeight/height};}
// Use one CSS-pixel hit zone for both the hover hint and the actual drag.
function resizeGrip(r:Rect,p:Point):Grip|null {
 const nx=6*width/innerWidth, ny=6*height/innerHeight;
 if(p.x<r.x-nx||p.x>r.x+r.w+nx||p.y<r.y-ny||p.y>r.y+r.h+ny)return null;
 function side(value:number,start:number,size:number,pad:number):-1|0|1 {
  const a=Math.abs(value-start),b=Math.abs(value-start-size);
  return Math.min(a,b)>pad?0:a<=b?-1:1;
 }
 const h=side(p.x,r.x,r.w,nx),v=side(p.y,r.y,r.h,ny);
 return h||v?{h,v}:null;
}
function updateCursor() {
 let cursor=pickingWindow&&hovered?'pointer':'crosshair';
 if(ready&&active&&pointer&&!anchor){
  const grip=resize??(!move&&tool==='cursor'?resizeGrip(active,pointer):null);
  if(grip)cursor=!grip.h?'ns-resize':!grip.v?'ew-resize':grip.h===grip.v?'nwse-resize':'nesw-resize';
  else if(move||(tool==='cursor'&&contains(active,pointer)))cursor='move';
  else if(tool==='text'&&contains(active,pointer))cursor='text';
 }
 if(hit.style.cursor!==cursor)hit.style.cursor=cursor;
}
function renderMark(ctx:CanvasRenderingContext2D,m:Mark, raster:CanvasImageSource) {
 const a=m.points[0], b=m.points.at(-1)!;
 const r=rect(a,b), scale=Math.max(1,width/1600);
 ctx.strokeStyle=m.color;ctx.fillStyle=m.color;ctx.lineWidth=3*scale;ctx.lineCap='round';ctx.lineJoin='round';
 ctx.beginPath();
 if(m.tool==='box') {ctx.strokeRect(r.x,r.y,r.w,r.h);return;}
 if(m.tool==='oval') {ctx.ellipse(r.x+r.w/2,r.y+r.h/2,r.w/2,r.h/2,0,0,2*Math.PI);ctx.stroke();return;}
 if(m.tool==='text'){ctx.font='600 '+Math.round(22*scale)+'px system-ui';ctx.textBaseline='top';ctx.fillText(m.text??'',a.x,a.y);return;}
 if(m.tool==='pixel'){
   if(r.w<2||r.h<2)return;
   const tmp=document.createElement('canvas');tmp.width=Math.max(1,Math.ceil(r.w/(9*scale)));tmp.height=Math.max(1,Math.ceil(r.h/(9*scale)));
   const t=tmp.getContext('2d')!;t.drawImage(raster,r.x,r.y,r.w,r.h,0,0,tmp.width,tmp.height);
   ctx.imageSmoothingEnabled=false;ctx.drawImage(tmp,r.x,r.y,r.w,r.h);ctx.imageSmoothingEnabled=true;return;
 }
 ctx.moveTo(a.x,a.y);
 for(const p of m.points.slice(1))ctx.lineTo(p.x,p.y);
 if(m.tool==='arrow'){
   const angle=Math.atan2(b.y-a.y,b.x-a.x), length=13*scale;
   for(const d of [-1,1]){ctx.moveTo(b.x,b.y);ctx.lineTo(b.x-length*Math.cos(angle+d*.55),b.y-length*Math.sin(angle+d*.55));}
 }
 ctx.stroke();
}
function drawMarks() {
 const hasMarks=!!active&&(marks.length>0||!!draft);
 if(!hasMarks&&!marksVisible)return;
 context.clearRect(0,0,width,height);
 marksVisible=hasMarks;
 if(hasMarks&&active){
  context.save();context.beginPath();context.rect(active.x,active.y,active.w,active.h);context.clip();
  for(const m of marks)renderMark(context,m,frame);
  if(draft)renderMark(context,draft,frame);
  context.restore();
 }
}
function queueRefresh() {
 if(!refreshId)refreshId=requestAnimationFrame(refresh);
}
function pickAt(p:Point|null):Rect|null {
 return p&&candidates ? candidates.find(r=>p.x>=r.x&&p.x<r.x+r.w&&p.y>=r.y&&p.y<r.y+r.h)??null : null;
}
function updateWindowHover() {
 const next=pickAt(pointer);
 if(next!==hovered){hovered=next;updateCursor();queueRefresh();}
}
function loadCandidates() {
 if(candidateRequest || candidates || pickerFailed || !native)return;
 const current=serial;
 candidateRequest=invoke<WindowSnapshot>('window_candidates',{serial:current}).then(({display:d,windows,pointer:initial})=>{
  if(serial!==current||!ready)return;
  const px=(x:number)=>clamp(Math.round((x-d.x)*width/d.w),0,width);
  const py=(y:number)=>clamp(Math.round((y-d.y)*height/d.h),0,height);
  candidates=windows.map(r=>({x:px(r.x),y:py(r.y),w:px(r.x+r.w)-px(r.x),h:py(r.y+r.h)-py(r.y)}))
    .filter(r=>r.w>=4&&r.h>=4);
  if(pickingWindow){
   if(!pointer&&initial)pointer={x:px(initial[0]),y:py(initial[1])};
   hovered=pickAt(pointer);refresh();
  }
 }).catch(()=>{
  if(serial===current&&ready){pickerFailed=true;candidates=[];refresh();}
 });
}
function chooseMode(windowMode:boolean){
 if(!ready||working||anchor||move||resize||draft||editing)return;
 if(pickingWindow===windowMode)return;
 pickingWindow=windowMode;remembered=false;active=null;hovered=null;
 if(windowMode){loadCandidates();hovered=pickAt(pointer);}
 refresh();
}
modeArea.addEventListener('click',()=>chooseMode(false));
modeWindow.addEventListener('click',()=>chooseMode(true));
function refresh() {
 if(refreshId){cancelAnimationFrame(refreshId);refreshId=0;}
 updateCursor();
 drawMarks();
 const visible=active??(pickingWindow?hovered:null);
 tip.hidden=!ready||(!!active&&!remembered);
 if(!tip.hidden){
 modeArea.setAttribute('aria-pressed',String(!pickingWindow));
 modeWindow.setAttribute('aria-pressed',String(pickingWindow));
 modeHint.textContent=t(!pickingWindow?'Sürükleyerek başla':pickerFailed?'Pencere listesi alınamadı.':
  !candidates?'Pencereler aranıyor…':candidates.length?'Üzerine gel ve tıkla':'Bu ekranda seçilebilir pencere bulunamadı. Alan modunu kullanabilirsin.');
 }
 sel.hidden=!visible||visible.w<1||visible.h<1;
 sel.classList.toggle('preview',pickingWindow);
 // One mask is always in place, including before the first pointer event.
 shade.hidden=!sel.hidden;
 bar.hidden=!active||active.w<4||active.h<4||!!anchor||!!move||!!resize;
 measure.hidden=sel.hidden;
 if(!visible)return;
 const p=viewPoint(visible), size=viewPoint({x:visible.w,y:visible.h});
 Object.assign(sel.style,{left:p.x+'px',top:p.y+'px',width:size.x+'px',height:size.y+'px'});
 const b=pixelBounds(visible,width,height);
 measure.textContent=b.w+' × '+b.h;
 Object.assign(measure.style,{left:clamp(p.x,8,innerWidth-100)+'px',top:clamp(p.y-27,8,innerHeight-29)+'px'});
 if(!bar.hidden) {
   const below=p.y+size.y+9;
   Object.assign(bar.style,{left:clamp(p.x+size.x-bar.offsetWidth,8,innerWidth-bar.offsetWidth-8)+'px',
     top:clamp(below+bar.offsetHeight<innerHeight-8?below:p.y-bar.offsetHeight-9,8,innerHeight-bar.offsetHeight-8)+'px'});
 }
 for(const [id] of tools)bar.querySelector('[data-action="'+id+'"]')?.setAttribute('aria-pressed',String(id===tool));
 (bar.querySelector('[data-action="undo"]') as HTMLButtonElement).disabled=!marks.length;
 (bar.querySelector('[data-action="redo"]') as HTMLButtonElement).disabled=!redo.length;
}
function say(message:string,stay=false) {
 notice.textContent=t(message);notice.classList.toggle('shown',!!message);
 clearTimeout(notification);
 if(!stay)notification=window.setTimeout(()=>notice.classList.remove('shown'),2600);
}
function add(mark:Mark) {marks.push(mark);redo=[];}
function addText(p:Point) {
 editing?.blur();
 const input=document.createElement('input');input.className='annotation-text';input.maxLength=180;input.placeholder=t('Metin…');input.setAttribute('aria-label',t('Eklenen metin'));
 const at=viewPoint(p);input.style.left=clamp(at.x,5,innerWidth-230)+'px';input.style.top=clamp(at.y,4,innerHeight-36)+'px';
 input.style.color=color.value;root.append(input);editing=input;
 let cancelled=false;
 input.addEventListener('keydown',e=>{e.stopPropagation();if(e.key==='Escape'){cancelled=true;input.blur();}else if(e.key==='Enter')input.blur();});
 input.addEventListener('blur',()=>{if(!cancelled&&input.value.trim())add({tool:'text',points:[p],color:input.style.color,text:input.value.trim()});input.remove();editing=null;refresh();},{once:true});
 input.focus();
}
hit.addEventListener('pointerdown', e=>{
 if(!ready||working||e.button!==0)return;
 const p=pointer=imagePoint(e);
 if(pickingWindow){
  const picked=pickAt(p);
  if(!picked)return;
  active={...picked};hovered=null;pickingWindow=false;remembered=false;rememberArea();refresh();
  if(copyOnSelect||e.ctrlKey||e.metaKey)void output('copy');
  return;
 }
 remembered=false;
 if(active&&contains(active,p)&&tool==='text'){addText(p);return;}
 hit.setPointerCapture(e.pointerId);
 const grip=active&&tool==='cursor'?resizeGrip(active,p):null;
 if(active&&grip){resize={original:{...active},...grip};refresh();return;}
 if(active&&contains(active,p)&&tool==='cursor')move={original:{...active},at:p};
 else if(active&&contains(active,p)&&tool!=='cursor')draft={tool,points:[p,p],color:color.value};
 else{tool='cursor';marks=[];redo=[];anchor=p;active=rect(p,p);}
 refresh();
});
hit.addEventListener('pointermove',e=>{
 if(!ready)return;
 const p=pointer=imagePoint(e);
 if(pickingWindow){updateWindowHover();return;}
 if(!anchor&&!draft&&!move&&!resize){updateCursor();return;}
 if(anchor)active=rect(anchor,p);
 else if(resize){
   const o=resize.original;
   const left=resize.h===-1?clamp(p.x,0,o.x+o.w-5):o.x;
   const top=resize.v===-1?clamp(p.y,0,o.y+o.h-5):o.y;
   const right=resize.h===1?clamp(p.x,o.x+5,width):o.x+o.w;
   const bottom=resize.v===1?clamp(p.y,o.y+5,height):o.y+o.h;
   active={x:left,y:top,w:right-left,h:bottom-top};
 }
 else if(move){
   const o=move.original, x=clamp(o.x+p.x-move.at.x,0,width-o.w), y=clamp(o.y+p.y-move.at.y,0,height-o.h);
   const dx=x-active!.x,dy=y-active!.y;
   for(const m of [...marks,...redo])m.points=m.points.map(v=>({x:v.x+dx,y:v.y+dy}));
   active={...o,x,y};
 }else if(draft&&active){
   const point={x:clamp(p.x,active.x,active.x+active.w),y:clamp(p.y,active.y,active.y+active.h)};
   if(draft.tool==='pen')draft.points.push(point);else draft.points[1]=point;
 }
 queueRefresh();
});
hit.addEventListener('pointerleave',()=>{if(!resize&&!move){pointer=null;if(pickingWindow)updateWindowHover();else updateCursor();}});
function finish(e:PointerEvent) {
 pointer=e.type==='pointercancel'||!ready?null:imagePoint(e);
 if(hit.hasPointerCapture(e.pointerId))hit.releasePointerCapture(e.pointerId);
 if(draft&&e.type==='pointerup'){
  const a=draft.points[0],b=draft.points.at(-1)!;if(draft.points.length>2||Math.hypot(a.x-b.x,a.y-b.y)>2)add(draft);
 }
 if(anchor&&active&&(active.w<5||active.h<5))active=null;
 const autoCopy=!!(e.type==='pointerup'&&anchor&&active&&(copyOnSelect||e.ctrlKey||e.metaKey));
 if(e.type==='pointerup'&&(anchor||move||resize))rememberArea();
 anchor=move=draft=resize=null;refresh();
 if(autoCopy)void output('copy');
}
hit.addEventListener('pointerup',finish);hit.addEventListener('pointercancel',finish);
function reset() {remembered=false;pickingWindow=false;hovered=null;pointer=null;active=null;anchor=move=draft=resize=null;marks=[];redo=[];tool='cursor';refresh();}
async function dismiss(){
 if(working)return;
 if(native){
  ready=false;
  try {await invoke('dismiss');}
  catch(e) {ready=true;say(String(e));return;}
  frame.width=frame.height=overlay.width=overlay.height=1;
  width=height=1;
 }
 reset();
}
async function makeImage(raw:boolean,jpeg=false,quality=90){
 const r=pixelBounds(active!,width,height), canvas=document.createElement('canvas');
 canvas.width=r.w;canvas.height=r.h;
 const c=canvas.getContext('2d')!;
 c.drawImage(frame,r.x,r.y,r.w,r.h,0,0,r.w,r.h);
 if(!raw){c.translate(-r.x,-r.y);for(const m of marks)renderMark(c,m,frame);}
 return new Promise<Blob>((resolve,reject)=>canvas.toBlob(b=>b?resolve(b):reject(new Error('Görüntü oluşturulamadı.')),jpeg?'image/jpeg':'image/png',quality/100));
}
async function output(action:string) {
 if(!active||working)return;working=true;
 const busyAction=bar.querySelector<HTMLButtonElement>('[data-action="'+action+'"]')!;
 busyAction.disabled=true;
 if(action==='ocr')say('Metin okunuyor…',true);
 let done=false;
 try{
   const current=action==='save'&&native?await invoke<CaptureOptions>('capture_options'):defaultOptions;
   const jpeg=action==='save'&&current.saveFormat==='jpeg';
   const blob=await makeImage(action==='ocr',jpeg,current.jpegQuality);
   if(native){
     const now=new Date();
     const timestamp=new Date(now.getTime()-now.getTimezoneOffset()*60000).toISOString().slice(0,19).replace('T','_').replaceAll(':','-');
     const headers:Record<string,string>={'x-capture-action':action,'x-capture-timestamp':timestamp};
     if(action==='pin'){
       const r=pixelBounds(active!,width,height);
       headers['x-capture-region']=[r.x/width,r.y/height,r.w/width,r.h/height].join(',');
     }
     const note=await invoke<string>('export_png',new Uint8Array(await blob.arrayBuffer()),{headers});
     done=!!note&&action!=='ocr';say(note);
   } else if(action==='save'){
     const url=URL.createObjectURL(blob), link=document.createElement('a');
     link.href=url;link.download='Equinox Capture.'+(jpeg?'jpg':'png');link.click();window.setTimeout(()=>URL.revokeObjectURL(url),1000);say('Görüntü indirildi');
   } else if(action==='copy'&&navigator.clipboard?.write){
     await navigator.clipboard.write([new ClipboardItem({'image/png':blob})]);say('Görüntü panoya kopyalandı');
   } else say('Bu işlem masaüstü uygulamasında kullanılabilir.');
 }catch(e){say(String(e instanceof Error?e.message:e));}
 finally{working=false;busyAction.disabled=false;}
 if(done)await dismiss();
}
function action(id:string){
 if(tools.some(([v])=>v===id)){tool=id as Tool;refresh();return;}
 if(id==='undo'){const m=marks.pop();if(m)redo.push(m);refresh();}
 else if(id==='redo'){const m=redo.pop();if(m)marks.push(m);refresh();}
 else if(id==='close')void dismiss();
 else if(['copy','save','ocr','pin'].includes(id))void output(id);
}
bar.addEventListener('click',e=>{const b=(e.target as Element).closest<HTMLButtonElement>('button[data-action]');if(b)action(b.dataset.action!);});
window.addEventListener('keydown',e=>{
 if(editing)return;
 if(e.key==='Escape'){e.preventDefault();void dismiss();return;}
 if(e.target instanceof HTMLButtonElement && e.key==='Enter')return;
 const mod=e.metaKey||e.ctrlKey;
 const key=e.key.toLowerCase();
 if(!mod&&!e.altKey&&key==='w'&&ready&&(!active||remembered)&&!e.repeat){
  e.preventDefault();chooseMode(!pickingWindow);return;
 }
 const id=mod?({c:'copy',s:'save',z:e.shiftKey?'redo':'undo',y:'redo'} as Record<string,string>)[key]:e.key==='Enter'?'copy':undefined;
 if(mod&&key==='a'&&ready&&!working&&!anchor&&!move&&!resize){
  e.preventDefault(); pickingWindow=false;hovered=null;remembered=false;active={x:0,y:0,w:width,h:height}; rememberArea(); refresh(); return;
 }
 if(id&&active){e.preventDefault();action(id);}
});
window.addEventListener('resize',refresh);
function sizeFrame(w:number,h:number) {
 width=w;height=h;
 frame.width=overlay.width=w;
 frame.height=overlay.height=h;
}
function frameReady(windowMode=false){
 ready=true;say('');reset();
 if(windowMode){chooseMode(true);return;}
 if(!selectionKey)return;
 try{
  active=restoreSelection(JSON.parse(localStorage.getItem(storageKey)??'null'),selectionKey,width,height);
  remembered=!!active;refresh();
 }catch { /* Corrupt or unavailable state never blocks capture. */ }
}
if(native){
 void listen('clear-remembered-selection',()=>{try{localStorage.removeItem(storageKey);}catch{/* unavailable */}});
 void listen<FrameInfo>('capture-frame',async ({payload:info})=>{
  try{
    const bytes=await invoke<ArrayBuffer>('get_frame',{serial:info.serial});
    if(!validRgbaFrame(info.width,info.height,bytes.byteLength))throw new Error('Ekran görüntüsü geçersiz.');
    sizeFrame(info.width,info.height);
    raster.putImageData(new ImageData(new Uint8ClampedArray(bytes),width,height),0,0);
    language=info.interfaceLanguage;
    applyLanguage(language,document);
    selectionKey=info.selectionKey;
    copyOnSelect=info.copyOnSelect;
    serial=info.serial;candidates=null;candidateRequest=null;pickerFailed=false;
    frameReady(info.windowMode);
    await invoke('show_capture',{serial:info.serial});
  }catch(e){
    ready=false;
    console.error(e);
    await invoke('abort_capture',{serial:info.serial}).catch(console.error);
  }
 }).then(()=>invoke('ready'));
}else{
 const demo=document.createElement('canvas');demo.width=1600;demo.height=1000;
 const c=demo.getContext('2d')!;c.fillStyle='#e8e6e0';c.fillRect(0,0,1600,1000);
 c.fillStyle='#f7f6f1';c.fillRect(160,120,1280,760);c.fillStyle='#29263b';c.fillRect(160,120,1280,68);
 c.fillStyle='#fff';c.font='600 25px system-ui';c.fillText('Equinox / Tasarım notu',194,163);
 c.fillStyle='#26223a';c.font='600 68px system-ui';c.fillText('Sadece gerekeni yakala.',255,370);
 c.font='30px system-ui';c.fillText('Bir alan seç, işaretle ve paylaşmaya hazır ol.',260,455);
 c.fillStyle='#d9d3ed';c.fillRect(260,545,540,190);c.fillStyle='#ddd9d0';c.fillRect(825,545,410,190);
 sizeFrame(demo.width,demo.height);raster.drawImage(demo,0,0);candidates=[{x:160,y:120,w:1280,h:760}];frameReady();
}
