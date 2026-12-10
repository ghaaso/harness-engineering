import fs from 'fs';
const base = "C:/Users/User/Documents/projects/research-runs/";
const R = "C:/Users/User/Documents/projects/harness-engineering/";
export const rows = fs.readFileSync(R + "research-tree/build/units/kit-final/STEP1-TEXTS.jsonl", "utf8").trim().split("\n").map(JSON.parse).filter(x => x.state == "read in part");
export function resolve(x) {
  let p = x.path.split("\\").join("/");
  if (!/^[A-Za-z]:/.test(p)) p = base + p;
  p = p.replace(/ \(.*$/, "");
  let cands = [];
  if (fs.existsSync(p)) {
    const st = fs.statSync(p);
    if (st.isFile()) cands = [p];
    else {
      const f = fs.readdirSync(p);
      for (const n of ["text.txt", "text-treeguide.txt", "text-from-xml.txt", "tip94.txt", "program-analysis-graph-umich.txt", "1307.2968.txt", "bv_cvxbook.txt", "text-full.txt"]) if (f.includes(n)) cands.push(p + "/" + n);
      if (!cands.length) cands = f.filter(n => n.endsWith(".txt")).map(n => p + "/" + n);
    }
  }
  return { p, cands };
}
if ((process.argv[1]||"").endsWith("resolve.mjs")) {
  for (const x of rows) {
    const { p, cands } = resolve(x);
    const info = cands.map(c => { const t = fs.readFileSync(c, "utf8"); return c.split("/").pop() + ":" + t.split("\n").length + "L/" + t.length + "c"; });
    console.log(x.id, info.join(" ") || ("NOFILE " + p));
  }
}
