(() => {
  "use strict";
  const terminal = document.querySelector(".terminal");
  if (!terminal) return;
  const rows = Array.from(document.querySelectorAll(".shelf"), (section) => ({
    name: section.dataset.category,
    items: Array.from(section.querySelectorAll(".slot"), (link) => ({
      title: link.querySelector("strong").textContent,
      code: link.querySelector(".index").textContent,
      href: link.href
    })),
    cursor: 0, x: 0, lifts: new Map()
  })).filter((row) => row.items.length);
  if (!rows.length) return;

  const canvas = terminal.querySelector("canvas");
  const details = document.querySelector(".plain-index");
  const reduced = matchMedia("(prefers-reduced-motion: reduce)");
  const clamp = (x) => Math.min(1, Math.max(0, x));
  const smooth = (x) => { const t = clamp(x); return t * t * (3 - 2 * t); };
  const wrap = (x, n) => ((x % n) + n) % n;
  const approach = (from, to, dt, speed) =>
    reduced.matches ? to : to + (from - to) * Math.exp(-dt * speed);
  const mix = (a, b, t) => a + (b - a) * t;
  const dot = (a, b) => a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
  const sub = (a, b) => a.map((v, i) => v-b[i]);
  const cross = (a,b) => [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]];
  const normal = (v) => v.map((n) => n/Math.hypot(...v));

  function mesh() {
    const shape = [];
    const tri = (a,b,c,rgb) => { for (const p of [a,b,c]) shape.push(...p,...rgb); };
    const quad = (a,b,c,d,rgb) => { tri(a,b,c,rgb); tri(a,c,d,rgb); };
    const flat = (x1,x2,z1,z2,y,rgb) => quad([x1,y,z1],[x2,y,z1],[x2,y,z2],[x1,y,z2],rgb);
    return { shape, tri, quad, flat };
  }

  function makeCassette() {
    const {shape,tri,quad,flat} = mesh();
    const outline = (w,d,c,y) => [[-w+c,y,d],[w-c,y,d],[w,y,d-c],[w,y,-d+c],
      [w-c,y,-d],[-w+c,y,-d],[-w,y,-d+c],[-w,y,d-c]];
    const shell = (a,b,top,colors) => {
      for (let i=0;i<8;i++) {
        const j=(i+1)%8;
        quad(a[i],a[j],b[j],b[i],colors[i%4]);
        if (top) tri([0,b[0][1],0],b[i],b[j],top);
      }
    };
    const base=outline(.578,.377,.055,0), shoulder=outline(.62,.42,.065,.064);
    const lip=outline(.62,.42,.065,.245), lid=outline(.59,.386,.048,.298);
    shell(base,shoulder,null,[[.30,.39,.35],[.38,.45,.39],[.36,.43,.38],[.42,.49,.43]]);
    shell(shoulder,lip,null,[[.69,.72,.64],[.61,.66,.57],[.56,.63,.55],[.71,.74,.65]]);
    shell(lip,lid,[.88,.88,.78],[[.87,.90,.82],[.74,.80,.70],[.68,.76,.67],[.82,.87,.78]]);
    flat(-.50,.50,-.265,.25,.299,[.41,.54,.48]);
    flat(-.489,.489,-.253,.239,.300,[.62,.73,.64]);
    flat(-.547,.547,.28,.353,.301,[.22,.39,.30]);
    for (let i=0;i<8;i++) {
      const x=-.50+i*.043;
      flat(x,x+.018,.298,.334,.302,[.80,.88,.72]);
    }
    for (let i=0;i<4;i++) flat(.34+i*.046,.365+i*.046,.298,.336,.302,[.62,.72,.57]);
    function ring(x,z,y,inner,outer,color,n=32) {
      const at=(r,t)=>[x+r*Math.cos(t),y,z+r*Math.sin(t)];
      for(let i=0;i<n;i++){
        const a=i*2*Math.PI/n,b=(i+1)*2*Math.PI/n;
        quad(at(outer,a),at(outer,b),at(inner,b),at(inner,a),color);
      }
    }
    for(const x of [-.255,.255]){
      ring(x,0,.303,0,.213,[.43,.56,.49]);
      ring(x,0,.305,.174,.195,[.86,.91,.81]);
      ring(x,0,.307,.110,.158,[.29,.42,.35]);
      ring(x,0,.309,.103,.111,[.83,.90,.77]);
      ring(x,0,.311,0,.067,[.72,.79,.66]);
      ring(x,0,.313,0,.027,[.28,.40,.33],16);
      for (let i=0;i<6;i++) {
        const a=i*Math.PI/3+.19, at=(r,t)=>[x+r*Math.cos(t),.314,r*Math.sin(t)];
        quad(at(.103,a-.09),at(.103,a+.09),at(.065,a+.12),at(.065,a-.12),[.88,.91,.77]);
      }
    }
    for (const x of [-.515,.515]) for (const z of [-.310,.315]) {
      ring(x,z,.302,0,.024,[.47,.51,.41],12);
      flat(x-.013,x+.013,z-.004,z+.004,.304,[.79,.81,.67]);
    }
    quad([-.49,.10,.421],[.49,.10,.421],[.49,.143,.421],[-.49,.143,.421],[.23,.39,.32]);
    return new Float32Array(shape);
  }

  function init() {
    const gl = canvas.getContext("webgl", { antialias:true, alpha:false, powerPreference:"low-power" });
    if (!gl) return;
    const program = gl.createProgram();
    const shader = (type, code) => {
      const s = gl.createShader(type);
      gl.shaderSource(s, code);
      gl.compileShader(s);
      if (!gl.getShaderParameter(s,gl.COMPILE_STATUS)) throw Error(gl.getShaderInfoLog(s));
      gl.attachShader(program,s);
      gl.deleteShader(s);
    };
    shader(gl.VERTEX_SHADER,`
      attribute vec3 pos; attribute vec3 rgb;
      uniform vec3 eye, right, up, forward, world;
      uniform vec2 lens; uniform vec3 transform;
      uniform float glow;
      varying vec3 color;
      void main(){
        float s=sin(transform.x), c=cos(transform.x);
        vec3 p=vec3(pos.x*transform.z,pos.y,pos.z*transform.z);
        p=vec3(p.x,p.y*c-p.z*s,p.y*s+p.z*c)+world-eye;
        float d=dot(p,forward);
        gl_Position=vec4(dot(p,right)*lens.x,dot(p,up)*lens.y,1.002*d-0.2002,d);
        float fog=clamp((d-8.0)*0.035,0.0,0.46);
        vec3 lit=rgb*transform.y+vec3(0.064,0.09,0.043)*glow;
        color=mix(lit,vec3(0.776,0.795,0.711),fog);
      }`);
    shader(gl.FRAGMENT_SHADER,`
      precision mediump float;
      varying vec3 color;
      void main(){gl_FragColor=vec4(color,1.0);}`);
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program,gl.LINK_STATUS)) throw Error(gl.getProgramInfoLog(program));
    gl.useProgram(program);
    gl.enable(gl.DEPTH_TEST);
    const pos=gl.getAttribLocation(program,"pos"), rgb=gl.getAttribLocation(program,"rgb");
    gl.enableVertexAttribArray(pos);
    gl.enableVertexAttribArray(rgb);
    const uniform=Object.fromEntries(["eye","right","up","forward","world","lens","transform","glow"]
      .map((k)=>[k,gl.getUniformLocation(program,k)]));
    function model(data) {
      const buffer=gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER,buffer);
      gl.bufferData(gl.ARRAY_BUFFER,data,gl.STATIC_DRAW);
      return {buffer,count:data.length/6};
    }
    const cassette=model(makeCassette());
    const {shape,flat}=mesh();
    flat(-65,65,-65,65,-.23,[.755,.776,.692]);
    for(let i=-16;i<=16;i++){
      const x=i*1.43, z=i*1.21, shade=i%4===0?[.52,.60,.51]:[.66,.70,.60];
      flat(x-.013,x+.013,-19,19,-.222,shade);
      flat(-23,23,z-.012,z+.012,-.221,shade);
    }
    const ground=model(new Float32Array(shape));
    const rail=mesh();
    rail.flat(-7,7,-.50,.50,-.157,[.57,.623,.535]);
    rail.flat(-7,7,.45,.494,-.153,[.38,.48,.40]);
    rail.flat(-7,7,-.494,-.46,-.153,[.69,.724,.624]);
    const lane=model(new Float32Array(rail.shape));
    const shade=mesh();
    const shadeColor=[.45,.50,.42];
    for(let i=0;i<22;i++){
      const a=i*Math.PI/11,b=(i+1)*Math.PI/11;
      shade.tri([0,-.146,0],[.63*Math.cos(a),-.146,.40*Math.sin(a)],[.63*Math.cos(b),-.146,.40*Math.sin(b)],shadeColor);
    }
    const shadow=model(new Float32Array(shade.shape));
    function draw(m,x,y,z,pitch=0,brightness=1,scale=1,glow=0) {
      gl.bindBuffer(gl.ARRAY_BUFFER,m.buffer);
      gl.vertexAttribPointer(pos,3,gl.FLOAT,false,24,0);
      gl.vertexAttribPointer(rgb,3,gl.FLOAT,false,24,12);
      gl.uniform3f(uniform.world,x,y,z);
      gl.uniform3f(uniform.transform,pitch,brightness,scale);
      gl.uniform1f(uniform.glow,glow);
      gl.drawArrays(gl.TRIANGLES,0,m.count);
    }

    const category=terminal.querySelector(".category-switch");
    const reader=terminal.querySelector(".scene-read");
    const code=terminal.querySelector(".record-code");
    const title=terminal.querySelector(".scene-title");
    const buttons=["previous","next"].map((name)=>terminal.querySelector('[data-scene="'+name+'"]'));
    let active=0,rowAt=0,extracted=false,camSide=0;
    let width=1,height=1,started=0,until=0,tick=0,raf=0,hits=[],down;
    let needsWave=true;
    const spacing=1.43, rowSpacing=1.21;
    const choices=rows.map((row,i)=>{
      const button=document.createElement("button");
      button.type="button";button.textContent=row.name;
      button.addEventListener("click",()=>choose(i));
      category.append(button);
      return button;
    });
    function ui() {
      const row=rows[active], index=wrap(row.cursor,row.items.length);
      const record=row.items[index];
      terminal.dataset.category=row.name;
      terminal.dataset.index=String(index);
      terminal.dataset.extracted=String(extracted);
      code.textContent=`${record.code}  •  ${index+1}/${row.items.length}`;
      title.textContent=record.title;
      reader.href=record.href;
      choices.forEach((button,i)=>button.setAttribute("aria-pressed",String(i===active)));
      buttons.forEach((button)=>button.disabled=row.items.length<2);
    }
    function wake(wave=false) {
      const now=performance.now()/1000;
      if(wave && !reduced.matches) started=now;
      until=now+(reduced.matches?.08:1.8);
      if(!raf){tick=now;raf=requestAnimationFrame(frame);}
    }
    function set(nextRow,cursor,open=true) {
      active=nextRow; rows[active].cursor=cursor; extracted=open;
      ui();wake(true);
    }
    function choose(i){set(i,rows[i].cursor);}
    function step(direction){const row=rows[active];set(active,row.cursor+(row.items.length>1?direction:0));}
    function changeRow(direction){
      const i=wrap(active+direction,rows.length);
      choose(i);
      choices[i].scrollIntoView({block:"nearest",inline:"nearest"});
    }
    function reset() {extracted=false;ui();wake();}
    function viewFor(eye,target) {
      const forward=normal(sub(target,eye)), right=normal(cross(forward,[0,1,0]));
      return {eye,forward,right,up:cross(right,forward)};
    }
    function frame(ms) {
      raf=0;
      if(document.hidden) return;
      const time=ms/1000, dt=Math.max(.001,Math.min(.042,time-tick));
      tick=time;
      if(needsWave){needsWave=false;started=time;}
      const compact=width/height<1.08;
      const aspect=width/height, field=compact?1.72:2.20;
      rowAt=approach(rowAt,active,dt,8);
      camSide=approach(camSide,extracted?1:0,dt,6.6);
      const targetZ=-rowAt*rowSpacing;
      const view=viewFor([compact?1.36:mix(4.7,3.12,camSide),mix(6.1,5.25,camSide),
        targetZ+mix(6.8,6.25,camSide)], [mix(0,.18,camSide),mix(.14,.45,camSide),targetZ+mix(-.68,.13,camSide)]);
      gl.viewport(0,0,canvas.width,canvas.height);
      gl.clearColor(.778,.799,.714,1);
      gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT);
      for(const key of ["eye","right","up","forward"]) gl.uniform3fv(uniform[key],view[key]);
      gl.uniform2f(uniform.lens,field/aspect,field);
      const project=(point)=>{
        const vec=sub(point,view.eye), d=dot(vec,view.forward);
        return [(dot(vec,view.right)*field/aspect/d*.5+.5)*width,
          (.5-dot(vec,view.up)*field/d*.5)*height,d];
      };
      draw(ground,0,0,0);
      hits=[];
      rows.forEach((row,i)=>{
        row.x=approach(row.x,row.cursor,dt,11);
        if(i===active&&extracted&&!row.lifts.has(row.cursor)) row.lifts.set(row.cursor,0);
        for(const [slot,current] of row.lifts){
          const target=i===active&&extracted&&slot===row.cursor?1:0;
          const lift=approach(current,target,dt,9);
          if(target===0&&lift<.002) row.lifts.delete(slot);
          else row.lifts.set(slot,lift);
        }
        if(Math.abs(rowAt-i)>4.5) return;
        const laneZ=-i*rowSpacing;
        const activeRow=i===active, brightness=activeRow?1:.89;
        draw(lane,0,0,laneZ,0,activeRow?1.08:.94);
        const center=Math.round(row.x);
        // At most one cassette per real article, even for lanes with only one item.
        const edge=compact?2:4;
        const count=Math.min(row.items.length,2*edge+1);
        const left=Math.floor((count-1)/2);
        for(let slot=center-left;slot<center-left+count;slot++){
          const rel=slot-row.x, hovered=activeRow&&slot===row.cursor;
          const elapsed=time-started-(Math.abs(rel)*.065+Math.abs(i-active)*.09);
          const wave=reduced.matches||elapsed<=0||elapsed>=.91?0:
            .58*Math.sin(2*Math.PI*elapsed/.91)*Math.sin(Math.PI*elapsed/.91)*Math.exp(-Math.abs(rel)*.105);
          const entry=(!reduced.matches&&time-started<.90)?smooth((time-started+Math.abs(i-active)*.05)/.62):1;
          const lift=row.lifts.get(slot)||0;
          const pull=smooth((lift-.20)/.80);
          const raised=smooth(lift/.63);
          const x=rel*spacing+(pull*.13),z=laneZ+pull*.88;
          const y=Math.max(-.13,wave)+(raised*.63);
          const scale=Math.max(.15,entry);
          draw(shadow,x,0,z,0,brightness,scale*(1+.08*raised));
          draw(cassette,x,y,z,pull*-.23,brightness,scale,hovered?.5+pull*.5:0);
          const p=project([x,y+.14,z]);
          if(p[2]>.1&&p[0]>-70&&p[0]<width+70&&p[1]>-65&&p[1]<height+65){
            const horizontal=width*field/aspect/p[2]*.5;
            hits.push({i,slot,p,rx:horizontal*.56,ry:horizontal*.37});
          }
        }
      });
      if(time<until) raf=requestAnimationFrame(frame);
    }
    function resize() {
      const bounds=canvas.getBoundingClientRect();
      width=Math.max(1,bounds.width);height=Math.max(1,bounds.height);
      const dpr=Math.min(devicePixelRatio||1,1.65);
      canvas.width=Math.round(width*dpr);canvas.height=Math.round(height*dpr);
      wake();
    }
    function picked(x,y){
      return hits.map((hit)=>({
        hit,
        d:((x-hit.p[0])/hit.rx)**2+((y-hit.p[1])/hit.ry)**2
      })).filter(({d})=>d<1.45).sort((a,b)=>a.d-b.d||a.hit.p[2]-b.hit.p[2])[0]?.hit;
    }
    canvas.addEventListener("pointerdown",(event)=>{
      if(!event.isPrimary||event.button!==0)return;
      down={id:event.pointerId,x:event.clientX,y:event.clientY};
      canvas.setPointerCapture(event.pointerId);
    });
    canvas.addEventListener("pointercancel",()=>{down=null;});
    canvas.addEventListener("pointerup",(event)=>{
      if(!down||down.id!==event.pointerId)return;
      const dx=event.clientX-down.x,dy=event.clientY-down.y;down=null;
      if(Math.abs(dx)>32&&Math.abs(dx)>1.2*Math.abs(dy)){
        step(dx<0?1:-1);return;
      }
      if(Math.hypot(dx,dy)>14)return;
      const rect=canvas.getBoundingClientRect();
      const hit=picked(event.clientX-rect.left,event.clientY-rect.top);
      if(hit)set(hit.i,hit.slot);
    });
    canvas.addEventListener("keydown",(event)=>{
      const action = {
        ArrowLeft:()=>step(-1),ArrowRight:()=>step(1),ArrowUp:()=>changeRow(-1),ArrowDown:()=>changeRow(1),
        Enter:()=>reader.click(),Escape:reset
      }[event.key];
      if(action){event.preventDefault();action();}
    });
    canvas.addEventListener("webglcontextlost",(event)=>{
      event.preventDefault();cancelAnimationFrame(raf);raf=0;
      terminal.hidden=true;details.open=true;document.body.classList.remove("has-scene");
    },{once:true});
    buttons[0].addEventListener("click",()=>step(-1));
    buttons[1].addEventListener("click",()=>step(1));
    terminal.querySelector('[data-scene="replay"]').addEventListener("click",()=>{
      extracted=false;ui();wake(true);
    });
    reduced.addEventListener("change",()=>wake());
    document.addEventListener("visibilitychange",()=>{if(!document.hidden&&!terminal.hidden)wake();});
    terminal.hidden=false;
    document.body.classList.add("has-scene");
    details.open=false;
    ui();resize();
    new ResizeObserver(resize).observe(canvas);
  }
  try{init();}catch(error){console.warn("3D 档案初始化失败，保留文字目录",error);}
})();
