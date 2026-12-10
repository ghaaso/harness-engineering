const fs=require('fs');let s=fs.readFileSync('norm.mjs','utf8');
s=s.split('/D1[12]d/g').join(String.raw`/D1[12]\d/g`).split('section d+[').join(String.raw`section \d+[`);
fs.writeFileSync('norm.mjs',s);
