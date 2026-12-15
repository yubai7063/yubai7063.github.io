import { ArchiveScene } from "rhine-source/scene";
import { archiveColumns, columnFiles, records } from "./data.js";
import { catCassette } from "./model.js";

const terminal=document.querySelector(".terminal");
const mount=document.querySelector(".scene-mount");
const fallback=document.querySelector(".plain-index");
const motion=matchMedia("(prefers-reduced-motion: reduce)");
const wrap=(x,n)=>((x%n)+n)%n;
const clamp=(x)=>Math.min(1,Math.max(0,x));
const ease=(x)=>{const t=clamp(x);return t*t*(3-2*t)};

async function start(){
  if(!terminal||!mount||!records.length)return;
  const controls=terminal.querySelector(".category-switch");
  const reader=terminal.querySelector(".scene-read");
  const title=terminal.querySelector(".scene-title");
  const code=terminal.querySelector(".record-code");
  const prev=terminal.querySelector('[data-scene="previous"]');
  const next=terminal.querySelector('[data-scene="next"]');
  const replay=terminal.querySelector('[data-scene="replay"]');
  const remembered=archiveColumns.map(()=>0);
  let current=0, mode="archive", epoch=null, raf=0, failed=false;
  terminal.hidden=false;
  let scene;
  try{
    scene=new ArchiveScene(mount, undefined, false, "refined");
    scene.select(0);
    await scene.load(undefined,catCassette());
  }catch(error){
    scene?.dispose();
    terminal.hidden=true;
    throw error;
  }
  const canvas=mount.querySelector("canvas");
  const stage=mount.closest(".stage");
  canvas.tabIndex=0;
  canvas.setAttribute("aria-label","三维档案阵列：方向键翻阅，Enter 阅读，Esc 归位");
  canvas.style.touchAction="pan-y";
  canvas.style.cursor="grab";
  const buttons=archiveColumns.map((name,lane)=>{
    const button=document.createElement("button");
    button.type="button";
    button.textContent=name;
    button.addEventListener("click",()=>switchLane(lane));
    controls.append(button);return button;
  });
  function state(){
    const record=records[current],files=columnFiles(record.lane);
    const ordinal=files.indexOf(current);
    terminal.dataset.category=record.category;
    terminal.dataset.index=String(ordinal);
    terminal.dataset.extracted=String(mode==="detail");
    terminal.dataset.renderer="rhine-upstream";
    code.textContent=`${record.id}  ·  ${ordinal+1} / ${files.length}`;
    title.textContent=record.title; reader.href=record.source;
    buttons.forEach((button,i)=>button.setAttribute("aria-pressed",String(i===record.lane)));
    prev.disabled=next.disabled=files.length<2;
  }
  function set(index,{nextMode=mode,navigation}={}){
    if(!records[index])return;
    if(epoch!==null){epoch=null;scene.setMode("archive");}
    current=index;
    const lane=records[index].lane;
    remembered[lane]=columnFiles(lane).indexOf(index);
    scene.select(index,navigation);
    if(nextMode!==mode){mode=nextMode;scene.setMode(nextMode);}
    state();
  }
  function move(dir){
    const files=columnFiles(records[current].lane);
    if(files.length>1)set(files[wrap(files.indexOf(current)+dir,files.length)],{
      nextMode:"archive",navigation:{axis:"row",direction:dir}
    });
  }
  function switchLane(lane,dir){
    const files=columnFiles(lane);
    set(files[remembered[lane]],{nextMode:"archive",navigation:dir?{axis:"lane",direction:dir}:undefined});
  }
  function play(){
    if(motion.matches){mode="archive";scene.setMode(mode);state();return;}
    epoch=performance.now()/1000;
    mode="archive";scene.setMode("hidden");state();
  }
  function resize(){
    const {width,height}=mount.getBoundingClientRect();
    stage.dataset.layout=width/height<1.08?"compact":epoch!==null?"opening":"desktop";
    scene.resize();
  }
  function frame(ms){
    if(failed)return;
    raf=requestAnimationFrame(frame);
    if(document.hidden)return;
    const now=ms/1000;
    if(epoch!==null){
      const t=21.9+Math.max(0,now-epoch);
      if(t<29.45){
        scene.update(now,{
          time:t,reveal:ease((t-22)/.4),lift:ease((t-26)/1.8),
          zoom:.55*ease((t-27.3)/1.65)+.45*ease((t-29)/5)
        });
        return;
      }
      epoch=null;mode="detail";scene.setMode(mode);state();resize();
    }
    scene.update(now);
  }
  const observer=new ResizeObserver(resize);
  function fail(event){
    event?.preventDefault();
    failed=true;cancelAnimationFrame(raf);observer.disconnect();
    terminal.hidden=true;fallback.open=true;document.body.classList.remove("has-scene");
  }
  canvas.addEventListener("webglcontextlost",fail,{once:true});
  motion.addEventListener("change",()=>{
    scene.setReduced(motion.matches);
    if(motion.matches&&epoch!==null){epoch=null;mode="archive";scene.setMode(mode);state();resize();}
  });
  canvas.addEventListener("keydown",(event)=>{
    const lane=records[current].lane;
    const actions={
      ArrowLeft:()=>move(-1),ArrowRight:()=>move(1),
      ArrowUp:()=>switchLane(wrap(lane-1,archiveColumns.length),-1),
      ArrowDown:()=>switchLane(wrap(lane+1,archiveColumns.length),1),
      Enter:()=>reader.click(),
      Escape:()=>{epoch=null;mode="archive";scene.setMode(mode);state();}
    };
    if(actions[event.key]){event.preventDefault();actions[event.key]();}
  });
  prev.addEventListener("click",()=>move(-1));next.addEventListener("click",()=>move(1));
  replay.addEventListener("click",()=>{play();resize();});
  scene.onNavigate=(axis,direction)=>axis==="row"
    ? move(direction) : switchLane(wrap(records[current].lane+direction,archiveColumns.length),direction);
  scene.onSelect=(index,cell)=>set(index,{nextMode:"archive",navigation:cell?{cell}:undefined});
  scene.onTap=(index,cell)=>set(index,{nextMode:"detail",navigation:{cell}});
  scene.setReduced(motion.matches);
  if(matchMedia("(max-width: 700px)").matches)
    scene.setQuality({scale:85,pixelRatio:1,shadows:1024,aoSamples:0,depthOfField:45,transmission:.5});
  else
    scene.setQuality({scale:95,pixelRatio:1,shadows:1024,aoSamples:16,aoResolution:.5,depthOfField:65,transmission:.75});
  document.body.classList.add("has-scene");
  fallback.open=false;
  scene.setMode("archive");
  play();state();resize();observer.observe(mount);
  raf=requestAnimationFrame(frame);
}
start().catch(error=>console.warn("RhineLabUI 3D unavailable; using text index.",error));
