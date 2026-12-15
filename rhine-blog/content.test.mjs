import assert from "node:assert/strict";
import { test } from "node:test";
import { mkdtemp,readFile,rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { assembleArchive } from "./content.mjs";

test("one archive and fallback picture per blog URL, ordered categories and safe cover links",async()=>{
 const dir=await mkdtemp(join(tmpdir(),"cat-cover-test-"));
 try{
  const posts=[
   {url:"/blog/new/",title:"<A> & B",description:"New",date:"2026-10-02",tags:["Rust","Secondary"]},
   {url:"/blog/old/",title:"Older",date:"2026-10-01",tags:["Rust"]},
   {url:"/blog/loose/",title:"No category",date:"2026-09-01",tags:[]}
  ];
  const out=await assembleArchive(posts,[{url:"/blog/new/",cover:"/assets/new.png"},{url:"/blog/old/",cover:"javascript:alert(1)"}],dir);
  assert.deepEqual(out.columns,["Rust","未分类"]);
  assert.deepEqual(out.records.map(x=>x.source),posts.map(x=>x.url));
  assert.equal(out.records[0].cover,"/assets/new.png");
  assert.equal(out.records[1].cover,"");
  assert.equal(new Set(out.records.map(x=>x.fallback)).size,posts.length);
  assert.match(await readFile(join(dir,"public",out.records[0].fallback),"utf8"),/&lt;A&gt; &amp; B/);
 }finally{await rm(dir,{recursive:true,force:true});}
});
