import * as THREE from "three";
import { records } from "./data";
import { assetUrl } from "./asset-url";

const WIDTH=240, HEIGHT=164;
const CHANNELS=Math.min(16,Math.ceil(Math.sqrt(records.length)));
const PER_PAGE=CHANNELS*CHANNELS;
const CAPACITY=2048;
function crop(ctx: CanvasRenderingContext2D,img:HTMLImageElement,x:number,y:number,w:number,h:number) {
  const ratio=Math.max(w/img.naturalWidth,h/img.naturalHeight);
  const iw=w/ratio,ih=h/ratio;
  ctx.drawImage(img,(img.naturalWidth-iw)/2,(img.naturalHeight-ih)/2,iw,ih,x,y,w,h);
}

export class PictureLayer {
  private pages: { canvas:HTMLCanvasElement; ctx:CanvasRenderingContext2D; texture:THREE.CanvasTexture; grid:THREE.InstancedMesh; uv:THREE.InstancedBufferAttribute; count:number; changed:boolean }[]=[];
  private selected:THREE.Mesh | undefined;
  private dead=false;

  constructor(private scene:THREE.Scene, private model:THREE.Group, private dirty:()=>void) {}

  init() {
    const width=CHANNELS*WIDTH, height=CHANNELS*HEIGHT;
    for(let p=0;p<Math.ceil(records.length/PER_PAGE);p++){
      const canvas=document.createElement("canvas");
      canvas.width=width;canvas.height=height;
      const ctx=canvas.getContext("2d")!;
      ctx.fillStyle="#ded4c3";ctx.fillRect(0,0,width,height);
      const texture=new THREE.CanvasTexture(canvas);
      texture.colorSpace=THREE.SRGBColorSpace;
      texture.generateMipmaps=false;
      texture.minFilter=THREE.LinearFilter;
      texture.anisotropy=4;
      // A narrow, upward-facing picture strip rides on every cassette spine.
      const plane=new THREE.PlaneGeometry(4.32,.28);
      plane.rotateX(-Math.PI/2);
      plane.translate(0,3.704,.018);
      const uv=new THREE.InstancedBufferAttribute(new Float32Array(CAPACITY*2),2);
      uv.setUsage(THREE.DynamicDrawUsage);
      plane.setAttribute("coverTile",uv);
      const mat=new THREE.MeshBasicMaterial({map:texture,toneMapped:false,side:THREE.DoubleSide});
      mat.onBeforeCompile=shader=>{
        shader.vertexShader="attribute vec2 coverTile;\n"+shader.vertexShader;
        shader.vertexShader=shader.vertexShader.replace("#include <uv_vertex>",
          `#include <uv_vertex>
          vMapUv = (coverTile + vec2(mix(.025,.975,vMapUv.x), mix(.39,.61,vMapUv.y))) / ${CHANNELS.toFixed(1)};`);
      };
      mat.customProgramCacheKey=()=>`cat-cover-${CHANNELS}`;
      const grid=new THREE.InstancedMesh(plane,mat,CAPACITY);
      grid.instanceMatrix.setUsage(THREE.DynamicDrawUsage);
      grid.frustumCulled=false;grid.count=0;
      this.scene.add(grid);this.pages.push({canvas,ctx,texture,grid,uv,count:0,changed:false});
    }
    // Selected cover faces the user and moves with the original model group.
    const front=new THREE.PlaneGeometry(3.72,2.52);
    this.selected=new THREE.Mesh(front,new THREE.MeshBasicMaterial({toneMapped:false,side:THREE.DoubleSide}));
    this.selected.name="cat-blog-picture";
    this.selected.position.set(0,1.55,.278);
    this.model.add(this.selected);
    this.model.children.unshift(this.model.children.pop()!);
    this.selected.renderOrder=11;
    for(const [i,record] of records.entries()){
      const [{ctx,texture},x,y]=this.tile(i);
      const paint=(src:string,tryFallback:boolean)=>{
        const img=new Image();
        img.crossOrigin="anonymous";
        img.onload=()=>{
          if(this.dead)return;
          crop(ctx,img,x*WIDTH,y*HEIGHT,WIDTH,HEIGHT);
          texture.needsUpdate=true;
          this.dirty();
        };
        if(tryFallback)img.onerror=()=>paint(assetUrl(record.fallback),false);
        img.src=src;
      };
      paint(record.cover||assetUrl(record.fallback),Boolean(record.cover));
    }
  }
  private tile(i:number): [typeof this.pages[number],number,number] {
    const t=i%PER_PAGE;
    return [this.pages[Math.floor(i/PER_PAGE)],t%CHANNELS,Math.floor(t/CHANNELS)];
  }
  begin(){for(const p of this.pages){p.count=0;p.changed=false;}}
  put(index:number,matrix:THREE.Matrix4){
    const [p,x,y]=this.tile(index);
    if(!p||p.count===CAPACITY)return;
    const off=p.count*16;
    const target=p.grid.instanceMatrix.array;
    if(matrix.elements.some((v,i)=>Math.fround(v)!==target[off+i])){
      p.grid.setMatrixAt(p.count,matrix);p.changed=true;
    }
    if(p.uv.getX(p.count)!==x||p.uv.getY(p.count)!==CHANNELS-y-1){
      p.uv.setXY(p.count,x,CHANNELS-y-1);p.changed=true;
    }
    p.count++;
  }
  end(){
    for(const p of this.pages){
      p.grid.count=p.count;
      if(p.changed){p.grid.instanceMatrix.needsUpdate=true;p.uv.needsUpdate=true;}
    }
  }
  select(index:number){
    if(!this.selected)return;
    const [p,x,y]=this.tile(index);
    if(!p)return;
    const uv=this.selected.geometry.attributes.uv;
    const v=CHANNELS-y-1;
    uv.setXY(0,(x+.02)/CHANNELS,(v+.98)/CHANNELS);
    uv.setXY(1,(x+.98)/CHANNELS,(v+.98)/CHANNELS);
    uv.setXY(2,(x+.02)/CHANNELS,(v+.02)/CHANNELS);
    uv.setXY(3,(x+.98)/CHANNELS,(v+.02)/CHANNELS);
    uv.needsUpdate=true;
    const mat=this.selected.material as THREE.MeshBasicMaterial;mat.map=p.texture;mat.needsUpdate=true;
  }
  dispose(){
    this.dead=true;
    for(const {texture,grid} of this.pages){
      this.scene.remove(grid);
      grid.geometry.dispose();
      (grid.material as THREE.Material).dispose();
      grid.dispose();texture.dispose();
    }
    if(this.selected){
      this.model.remove(this.selected);
      this.selected.geometry.dispose();
      (this.selected.material as THREE.Material).dispose();
      this.selected=undefined;
    }
  }
}
