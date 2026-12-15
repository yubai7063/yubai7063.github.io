import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

export async function adapt(staging){
  const src=join(staging,"src");
  const patch=(s,a,b)=>{
    if(!s.includes(a)) throw Error("Pinned upstream source no longer matches: "+a);
    return s.replace(a,b);
  };
  async function read(name){return readFile(join(src,name),"utf8");}
  async function save(name,text){return writeFile(join(src,name),text);}
  let s=await read("data.ts");
  s=patch(s,"  source: string;","  source: string;\n  cover: string;\n  fallback: string;");
  s=patch(s,"slot: lane * 32 + row","slot: lane * 32 + row % 32");
  s=patch(s,"return files[Math.max(0, Math.min(files.length - 1, (slot % 32) - 12))];","return files[Math.max(0, Math.min(files.length - 1, (slot % 32) - 12))] ?? 0;");
  await save("data.ts",s);
  s=await read("archive-loop.ts");
  s=patch(s,"export const LOOP_COLUMNS = 9;","export const LOOP_COLUMNS = archiveColumns.length + 4;");
  s=patch(s,"const POOL_LANES = [0, 1, 2, 3, 4, -2, -1, 5, 6];","const POOL_LANES = [...archiveColumns.keys(), -2, -1, archiveColumns.length, archiveColumns.length+1];");
  await save("archive-loop.ts",s);
  s=await read("scene.ts");
  s=patch(s,'import * as THREE from "three";','import * as THREE from "three";\nimport { PictureLayer } from "./picture-layer";');
  s=patch(s,'import { fileAtSlot, fileLocation } from "./data";','import { archiveColumns, columnFiles, fileAtSlot, fileLocation } from "./data";');
  s=patch(s,"  private model = new THREE.Group();","  private model = new THREE.Group();\n  private pictures?: PictureLayer;");
  s=patch(s,"  dispose() {","  dispose() {\n    this.pictures?.dispose();");
  s=patch(s,"    this.scene.add(this.model);","    this.scene.add(this.model);\n    this.pictures = new PictureLayer(this.scene, this.model, () => this.renderState.invalidate());\n    this.pictures.init();\n    this.pictures.select(fileAtSlot(this.selectedSlot));");
  s=patch(s,"      const group = this.model.clone(true);","      const group = this.model.clone(true);\n      const cover = group.getObjectByName('cat-blog-picture'); if (cover) group.remove(cover);");
  s=patch(s,"    this.drawLabel(index);","    this.drawLabel(index);\n    this.pictures?.select(index);");
  s=patch(s,"    for (const cell of this.cells) {\n      const { row, lane } = cell;", "    this.pictures?.begin();\n    for (const cell of this.cells) {\n      const { row, lane } = cell;");
  s=patch(s,"      this.drawnCells.push(cell);","      this.drawnCells.push(cell);\n      this.pictures?.put(fileAtCell(cell), this.dummy.matrix);");
  s=patch(s,"    const countChanged = this.instances[0].count", "    this.pictures?.end();\n    const countChanged = this.instances[0].count");
  s=patch(s,"    const shift = {","    const lanePeriod = archiveColumns.length;\n    const rowPeriod = columnFiles((this.selectedCell.lane % lanePeriod + lanePeriod) % lanePeriod).length || 1;\n    const shift = {");
  s=patch(s,"Math.round((this.selectedCell.lane - 2) / 5) * 5","Math.round(this.selectedCell.lane / lanePeriod) * lanePeriod");
  s=patch(s,"Math.floor((this.selectedCell.row - 12) / 8) * 8","Math.floor((this.selectedCell.row - 12) / rowPeriod) * rowPeriod");
  await save("scene.ts",s);
  s=await read("main.ts");
  s=patch(s,'import "./style.css";','import "./style.css";\nimport "./pictures.css";');
  s=patch(s,"const fileTicks = [","let fileTicks = [");
  s=patch(s,"  fileTicks.forEach((button, slot) => {",`  if (fileTicks.length !== files.length) {
    $("#file-ticks").replaceChildren(...files.map(() => document.createElement("button")));
    fileTicks = [...$("#file-ticks").querySelectorAll<HTMLButtonElement>("button")];
  }
  fileTicks.forEach((button, slot) => {`);
  s=patch(s,"    button.dataset.select = String(index);",`    if (button.dataset.select !== String(index) || !button.querySelector("img")) {
      const img = document.createElement("img");
      img.alt = "";
      img.loading = "lazy";
      img.src = record.cover || assetUrl(record.fallback);
      if (record.cover) img.addEventListener("error", () => {img.src = assetUrl(record.fallback)}, {once:true});
      button.replaceChildren(img);
    }
    button.dataset.select = String(index);`);
  s=patch(s,'  <h2>${escapeHtml(r.en)}</h2><div class="detail-title-cn">${escapeHtml(r.title)}<span>${escapeHtml(r.category)}</span></div>',`  <h2>\${escapeHtml(r.title)}</h2><div class="detail-title-cn">\${escapeHtml(r.category)}</div>
  <figure class="cat-article-cover"><img alt="文章封面" src="\${escapeHtml(r.cover || assetUrl(r.fallback))}"></figure>`);
  s=patch(s,'  $("#detail-content").setAttribute("tabindex", "-1");',`  if (r.cover) $(".cat-article-cover img").addEventListener("error", e => {
    (e.currentTarget as HTMLImageElement).src = assetUrl(r.fallback);
  }, {once:true});
  $("#detail-content").setAttribute("tabindex", "-1");`);
  s=patch(s,'target="_blank" rel="noopener">设定参考 ↗','>阅读原文 ↗');
  s=patch(s,'  setTimeout(() => void initPwa(notify), 1500);','  // This local blog preview does not install upstream’s service worker.');
  // Add the original article affordance without changing the upstream boot and scene.
  await save("main.ts",s);
  const index=join(staging,"index.html");
  const page=await readFile(index,"utf8");
  await writeFile(index,page.replace(/\s*<link rel="manifest"[^>]*>/,""));
}
