import * as T from "three";
import { RoundedBoxGeometry } from "three/addons/geometries/RoundedBoxGeometry.js";
import { mergeGeometries } from "three/addons/utils/BufferGeometryUtils.js";

// New, unbranded asset. Geometry is upright so it sits on the upstream
// carousel rail, with the same physical material names as ArchiveScene.
export function catCassette() {
  const group=new T.Group();
  const material=(name,color,params={})=>new T.MeshPhysicalMaterial({name,color,...params});
  const ceramic=material("Optical_Diffuser",0xeee8d6,{roughness:.62});
  const body=material("Ivory_Edges",0xf9f2e6,{roughness:.37});
  const shell=material("Frosted_Polymer",0xf7f1e5,{ior:1.46,roughness:.22});
  const metal=material("Titanium_Fasteners",0x96998d,{metalness:.54,roughness:.34});
  const trace=material("Index_Inlay",0xbdb5a5,{roughness:.7});
  const opaque=material("Internal_Ceramic",0xe2dcce,{roughness:.6});
  const reels=material("Rotor_Core",0x6a766e,{roughness:.37,metalness:.24});
  const inset=material("Reel_Rim",0xd7cfbd,{roughness:.42,metalness:.28});
  function add(geometry,mat,x,y,z,rx=0) {
    const mesh=new T.Mesh(geometry,mat);mesh.position.set(x,y,z);mesh.rotation.x=rx;
    group.add(mesh);return mesh;
  }
  const box=(w,h,d,r,mat,x,y,z)=>add(new RoundedBoxGeometry(w,h,d,2,r),mat,x,y,z);
  box(3.45,3.72,.29,.09,ceramic,0,1.86,-.122);
  box(3.53,.22,.45,.075,body,0,.17,.005);
  box(3.53,.24,.45,.075,body,0,3.55,.005);
  for(const x of [-1.69,1.69]) box(.17,3.45,.41,.06,body,x,1.85,0);
  box(3.16,2.39,.10,.045,opaque,0,1.49,.085);
  for(const x of [-.73,.73]){
    add(new T.CylinderGeometry(.58,.58,.072,36),reels,x,1.55,.172,Math.PI/2);
    add(new T.TorusGeometry(.56,.049,10,40),inset,x,1.55,.225);
    add(new T.TorusGeometry(.44,.023,8,36),inset,x,1.55,.229);
    add(new T.CylinderGeometry(.16,.16,.04,24),inset,x,1.55,.23,Math.PI/2);
    for(let i=0;i<7;i++){
      const angle=i*2*Math.PI/7;
      const spoke=box(.12,.29,.023,.015,inset,x+Math.cos(angle)*.28,1.55+Math.sin(angle)*.28,.228);
      spoke.rotation.z=angle-Math.PI/2;
    }
  }
  for (let i=0;i<7;i++) box(.035,.14+(i%2)*.06,.013,.005,trace,.68+i*.091,3.15,.244);
  for(const x of [-1.51,1.51])for(const y of [.35,3.43]){
    add(new T.CylinderGeometry(.062,.062,.02,16),metal,x,y,.246,Math.PI/2);
    box(.082,.013,.010,.002,opaque,x,y,.258);
  }
  box(3.26,3.31,.035,.015,shell,0,1.89,.258);
  group.updateMatrixWorld(true);
  const batches = new Map();
  for (const mesh of group.children) {
    const geo = (mesh.geometry.index ? mesh.geometry.toNonIndexed() : mesh.geometry.clone())
      .applyMatrix4(mesh.matrixWorld);
    const items = batches.get(mesh.material) ?? [];
    items.push(geo);
    batches.set(mesh.material,items);
    mesh.geometry.dispose();
  }
  return Array.from(batches).reduce((result,[mat,items])=>{
    result.add(new T.Mesh(mergeGeometries(items),mat));
    items.forEach(geo=>geo.dispose());
    return result;
  },new T.Group());
}
