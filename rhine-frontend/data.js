// The Rust build emits real, escaped anchor elements. Use those as the single
// source of truth so draft filtering, canonical URLs, and no-JS mode agree.
export const records = [];
const columns = [];
export const archiveColumns = [];
for (const shelf of document.querySelectorAll(".shelf")) {
  const items = [...shelf.querySelectorAll(".slot")];
  if (!items.length) continue;
  const lane = archiveColumns.length;
  const category = shelf.dataset.category;
  archiveColumns.push(category);
  columns.push(items.map((link,row) => {
    const index = records.length;
    records.push({
      lane, category, row: 12+row, source: link.href,
      title: link.querySelector("strong").textContent,
      date: link.querySelector("time").textContent,
      id: link.querySelector(".index").textContent
    });
    return index;
  }));
}
export const categories = archiveColumns;
export function columnFiles(lane) { return columns[lane] ?? []; }
export function fileLocation(index) {
  const {lane,row}=records[index];
  return {lane,row,slot:lane*32+((row%32)+32)%32};
}
export function fileAtSlot(slot) {
  const files=columnFiles(Math.floor(slot/32));
  return files[Math.max(0,Math.min(files.length-1,(slot%32)-12))] ?? 0;
}
