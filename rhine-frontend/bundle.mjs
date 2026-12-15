import { build } from "esbuild";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = dirname(fileURLToPath(import.meta.url));
const upstream = "https://github.com/LBEILC/RhineLabUI.git";
const sha = "928aed6c01d8869254fd62e2a0fce872aeca475a";
const tmp = process.env.RHINE_SOURCE ? null : mkdtempSync(join(tmpdir(), "cat-rhine-"));
const checkout = tmp ?? resolve(process.env.RHINE_SOURCE);
function git(...args) {
  return execFileSync("git", args, { cwd: checkout, encoding: "utf8" }).trim();
}
function patch(source, before, after) {
  if (!source.includes(before)) throw new Error("Upstream integration point not found: " + before);
  return source.replace(before, after);
}
try {
  if (tmp) {
    git("init", "-q");
    git("remote", "add", "origin", upstream);
    git("sparse-checkout", "set", "src");
    git("fetch", "-q", "--depth", "1", "origin", sha);
    git("checkout", "-q", "--detach", "FETCH_HEAD");
  }
  if (git("rev-parse", "HEAD") !== sha) throw new Error("Unexpected RhineLabUI revision");
  const src = join(checkout, "src");
  await build({
    absWorkingDir: root,
    entryPoints: ["entry.js"],
    outfile: "dist/rhine-scene.js",
    bundle: true, minify: true, format: "iife", target: "es2022",
    nodePaths: [join(root, "node_modules")],
    define: { "import.meta.env.BASE_URL": '"/"', "import.meta.env.PROD": "false" },
    banner: { js: "/*! RhineLabUI " + sha + "\n" + readFileSync(join(checkout, "LICENSE"), "utf8") + "\n*/" },
    plugins: [{
      name: "cat-archive-adapter",
      setup(b) {
        b.onResolve({ filter: /^rhine-source\/scene$/ }, () => ({ path: join(src,"scene.ts") }));
        b.onLoad({ filter: /\/(data|brand|visit|film-enabled|archive-loop|scene)\.ts$/ }, ({ path }) => {
          if (dirname(path) !== src) return;
          const name = path.split("/").at(-1);
          const adapters = {
            "data.ts": () => 'export * from ' + JSON.stringify(join(root, "data.js")),
            "brand.ts": () => 'export const labelMarkSvg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 80 40"><path d="M12 28V9L25 17H34L48 9V28C43 36 17 36 12 28Z" fill="none" stroke="#222522" stroke-width="3"/><path d="M22 24H26M34 24H38" stroke="#222522" stroke-width="3"/></svg>`;',
            "visit.ts": () => "export async function loadVisit(){return undefined}",
            "film-enabled.ts": () => "export const filmEnabled=false;",
            "archive-loop.ts": () => {
              let s = readFileSync(path,"utf8");
              s = patch(s,"export const LOOP_COLUMNS = 9;", "export const LOOP_COLUMNS = archiveColumns.length + 4;");
              return patch(s,"const POOL_LANES = [0, 1, 2, 3, 4, -2, -1, 5, 6];", "const POOL_LANES = [...archiveColumns.keys(), -2, -1, archiveColumns.length, archiveColumns.length + 1];");
            },
            "scene.ts": () => {
              let s=readFileSync(path,"utf8");
              s=patch(s,'import { fileAtSlot, fileLocation } from "./data";','import { archiveColumns, columnFiles, fileAtSlot, fileLocation } from "./data";');
              s=patch(s,'async load(assetUrl = publicAsset("assets/archive-cassette.glb")) {','async load(assetUrl = publicAsset("assets/archive-cassette.glb"), supplied?: THREE.Group) {');
              s=patch(s,'new GLTFLoader().loadAsync(assetUrl),','supplied ? Promise.resolve({scene:supplied}) : new GLTFLoader().loadAsync(assetUrl),');
              s=patch(s,'? Math.round((this.selectedCell.lane - 2) / 5) * 5','? Math.round(this.selectedCell.lane / archiveColumns.length) * archiveColumns.length');
              s=patch(s,'? Math.floor((this.selectedCell.row - 12) / 8) * 8','? Math.floor((this.selectedCell.row - 12) / (columnFiles(((this.selectedCell.lane % archiveColumns.length) + archiveColumns.length) % archiveColumns.length).length || 1)) * (columnFiles(((this.selectedCell.lane % archiveColumns.length) + archiveColumns.length) % archiveColumns.length).length || 1)');
              s=patch(s,'  onNavigate?:','  onTap?: (index: number, cell: ArchiveCell) => void;\n  onNavigate?:');
              s=patch(s,'if (cell) this.onSelect?.(fileAtCell(cell), cell);','if (cell) (this.onTap ?? this.onSelect)?.(fileAtCell(cell), cell);');
              return s.replaceAll("RHINE LAB, LLC.", "CAT BLOG").replaceAll("INTERNAL DATABASE","ARCHIVE INDEX").replaceAll("R L / I S","C A T");
            }
          };
          return { contents: adapters[name](), loader: "ts", resolveDir: src };
        });
      }
    }]
  });
} finally {
  if (tmp) rmSync(tmp, {recursive:true, force:true});
}
