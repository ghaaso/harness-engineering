import fs from 'fs';
const [,,file,a,b,mx]=process.argv;
const L=fs.readFileSync(file,"utf8").split("\n");
const out=[];
for(let i=(+a||1)-1;i<Math.min(L.length,+b||L.length);i++){const s=L[i].trim();if(s.length>8&&s.length<75&&/^[A-Z0-9]/.test(s)&&!/[.,;:]$/.test(s)&&s.split(" ").length>=2&&!/^(Figure|Fig|Table)/.test(s)&&!/[=\(\)]/.test(s)&&(L[i-1]||"").trim().length<75)out.push((i+1)+":"+s)}
console.log(out.join(" | ").slice(0,+mx||3000));
