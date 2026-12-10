import fs from 'fs';
const [,,file,a,b]=process.argv;
const L=fs.readFileSync(file,"utf8").split("\n");
const re=/^(\d+(\.\d+){0,3}\.?\s+[A-Z]|Appendix|APPENDIX|References|REFERENCES|Bibliography|BIBLIOGRAPHY|Acknowledg|ACKNOWLEDG|Chapter|CHAPTER|[IVX]+\.[A-Z]?\.?\s+[A-Z]|Abstract|ABSTRACT|Methods|Materials|MATERIALS|Conclusion|Discussion|Introduction|INTRODUCTION|Results|Supplement|Notes|Exercises|Glossary|#+ |Box \d|Table \d|Figure \d|Fig\. \d|Part [IVX\d]|[A-Z][A-Z ,\-]{6,60}$)/;
const out=[];
for(let i=(+a||1)-1;i<Math.min(L.length,+b||L.length);i++){const s=L[i].trim();if(s.length>2&&s.length<100&&re.test(s))out.push((i+1)+":"+s.slice(0,70))}
console.log(out.join(" | "));
