import { cp, copyFile, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { existsSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { join, dirname } from "node:path";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import { assembleArchive } from "./content.mjs";
import { adapt } from "./patch.mjs";

const dir=dirname(fileURLToPath(import.meta.url));
const root=dirname(dir);
const upstream=join(root,"RhineLabUI");
const stage=join(root,".rhine-blog-work");
const out=join(root,"html-rhine");
const run=(program,args,cwd)=>execFileSync(program,args,{cwd,stdio:"inherit"});
if(!existsSync(join(upstream,"package.json")))throw Error("Initialize the pinned upstream first: git submodule update --init");
await mkdir(stage,{recursive:true});
for(const item of ["src","public","content","index.html","vite.config.ts","tsconfig.json","package.json","package-lock.json","scripts","LICENSE"]){
  await cp(join(upstream,item),join(stage,item),{recursive:true,force:true});
}
await run("cargo",["run","--locked","--manifest-path","engine/Cargo.toml","--","build","--input","markdown","--output",out,"--rhine-media"],root);
const load=(file)=>readFile(join(out,file),"utf8").then(JSON.parse);
const posts=await load("search.json");
const media=await load("rhine-media.json");
await rm(join(out,"rhine-media.json"));
await rm(join(stage,"public","covers"),{recursive:true,force:true});
const archive=await assembleArchive(posts,media,stage);
await writeFile(join(stage,"content","archives.json"),JSON.stringify(archive,null,2)+"\n");
const exports=join(stage,"public","archives");
await rm(exports,{recursive:true,force:true});
await mkdir(exports,{recursive:true});
for(const record of archive.records){
  await writeFile(join(exports,"RHINE-LAB-"+record.id+".txt"),
    [record.title,record.date,record.abstract,record.source].join("\n\n")+"\n");
}
await copyFile(join(dir,"picture-layer.ts"),join(stage,"src","picture-layer.ts"));
await copyFile(join(dir,"pictures.css"),join(stage,"src","pictures.css"));
await adapt(stage);
// Skip upstream's fiction-data validator; the staging data is the compiled blog.
const marker=join(stage,".installed-lock");
const lock=createHash("sha256").update(await readFile(join(stage,"package-lock.json"))).digest("hex");
if(!existsSync(join(stage,"node_modules","vite","package.json")) ||
   !existsSync(join(stage,"node_modules","@kitlangton","rolling-number","dist")) ||
   !existsSync(marker) || (await readFile(marker,"utf8"))!==lock){
  run("npm",["ci","--ignore-scripts","--no-audit","--no-fund"],stage);
  run(process.execPath,["scripts/patch-rolling-number.mjs"],stage);
  await writeFile(marker,lock);
}
run("npm",["exec","--","vite","build","--base","/rhine/","--outDir",join(out,"rhine"),"--emptyOutDir"],stage);
console.log("Local preview: python3 -m http.server 8080 --bind 127.0.0.1 --directory html-rhine");
console.log("Open http://127.0.0.1:8080/rhine/?scene=archive");
