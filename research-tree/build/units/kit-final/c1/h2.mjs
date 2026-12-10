import fs from 'fs';
const [,,file,a,b,mx]=process.argv;
const L=fs.readFileSync(file,"utf8").split("\n");
const re=/^(\d+(\.\d+){0,3}\.?\s+[A-Z][A-Za-z]|[A-Z]\.?\d*(\.\d+)*\s+[A-Z][a-z]|Appendix|APPENDIX|References|REFERENCES|Bibliography|Acknowledg|ACKNOWLEDG|Chapter|CHAPTER|[IVX]+\.[A-Z]?\.?\s+[A-Z]|Abstract|ABSTRACT|Methods|METHODS|Materials|Conclusion|CONCLUSION|Discussion|DISCUSSION|Introduction|INTRODUCTION|Results|RESULTS|Supplement|Glossary|#+ |Part [IVX\d]|Related [Ww]ork|Limitations|Ethics|Contributions|Data availability|Code availability|Author)/;
const out=[];
for(let i=(+a||1)-1;i<Math.min(L.length,+b||L.length);i++){const s=L[i].trim();if(s.length>2&&s.length<80&&re.test(s)&&!/^\d+\.\s+[A-Z][a-z]+,?\s+[A-Z]\.?/.test(s)&&!/(Table|Figure|Fig\.) \d/.test(s))out.push((i+1)+":"+s.slice(0,55))}
console.log(out.join(" | ").slice(0,+mx||3500));
