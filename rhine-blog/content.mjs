import { createHash } from "node:crypto";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

const xml=s=>String(s).replace(/[&<>"']/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&apos;"})[c]);
function titleLines(text){
  const glyphs=[...text];
  return [glyphs.slice(0,14).join(""),glyphs.slice(14,28).join(""),glyphs.slice(28,42).join("")+(glyphs.length>42?"…":"")].filter(Boolean);
}
function makePoster({title,category,date},number){
  const palettes=[["#ddcbb3","#312820","#947552"],["#d6ded9","#243a36","#607669"],["#d2dbe1","#24394a","#6d8595"],["#ead6ce","#522928","#a46e62"]];
  const hash=createHash("sha256").update(category).digest()[0];
  const [paper,ink,accent]=palettes[hash%palettes.length];
  const lines=titleLines(title);
  return `<svg xmlns="http://www.w3.org/2000/svg" width="640" height="440" viewBox="0 0 640 440" role="img">
<title>${xml(title)}</title><rect width="640" height="440" fill="${paper}"/>
<path d="M25 25h590v390H25zM25 91h590M25 354h590" fill="none" stroke="${accent}" stroke-width="2"/>
<g font-family="system-ui,sans-serif" fill="${ink}">
<text x="49" y="67" font-size="23" font-weight="700">CAT BLOG / ${xml(category)}</text>
<text x="49" y="399" font-size="19">${xml(date)}</text>
<text x="582" y="399" font-size="19" text-anchor="end">NO.${number}</text>
${lines.map((line,i)=>`<text x="49" y="${165+i*54}" font-size="36" font-weight="700">${xml(line)}</text>`).join("")}</g></svg>`;
}
export async function assembleArchive(posts,coverRows,outDir){
  const media=new Map(coverRows.map(({url,cover})=>[url,cover]));
  const columns=[];
  const folders=new Set();
  const records=[];
  const covers=join(outDir,"public","covers");
  await mkdir(covers,{recursive:true});
  for(const post of posts){
    if(!/^\/blog\/[^/?#]+\/$/.test(post.url)) throw Error("Unexpected generated blog URL");
    const id="X-"+String(records.length+1).padStart(3,"0");
    const category=post.tags.find(t=>t.trim())?.trim()||"未分类";
    if(!folders.has(category)){folders.add(category);columns.push(category);}
    const fallback="covers/"+createHash("sha256").update(post.url).digest("hex").slice(0,16)+".svg";
    const raw=media.get(post.url);
    let cover="";
    if(raw){
      const u=new URL(raw,"https://cat-blog.invalid"+post.url);
      if(u.origin==="https://cat-blog.invalid") cover=u.pathname+u.search;
      else if(u.protocol==="https:") cover=u.href;
    }
    await writeFile(join(outDir,"public",fallback),makePoster({...post,category},id.slice(2)));
    records.push({id, title:post.title, en:post.title, category, department:category, date:post.date,
      lead:"Cat Blog", clearance:"PUBLIC", abstract:post.description||"", findings:post.tags,
      source:post.url, cover, fallback});
  }
  if(!records.length) throw Error("No published articles to display");
  return {categories:columns,columns,records};
}
