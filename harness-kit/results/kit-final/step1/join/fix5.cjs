const fs=require('fs');
let u=fs.readFileSync('umatch.mjs','utf8');
u=u.replace(".test(u.file||''); }", ".test((u.file||'').replace(/\\\\/g,'/')); }");
fs.writeFileSync('umatch.mjs',u);
let e=fs.readFileSync('earlier.mjs','utf8');
e=e.replace("return {abs, exists:true, files:[{name:path.basename(abs),bytes:st.size,ext}], plainBytes:['txt','md','rst','mdx'].includes(ext)?st.size:0};",
"let pb=['txt','md','rst','mdx'].includes(ext)?st.size:0; if(!pb){ const sib=[path.dirname(abs)+'/text.txt', abs.replace(/\\.[a-z]+$/i,'.txt')].find(q=>fs.existsSync(q)); if(sib) pb=fs.statSync(sib).size; }\n    return {abs, exists:true, files:[{name:path.basename(abs),bytes:st.size,ext}], plainBytes:pb};");
fs.writeFileSync('earlier.mjs',e);
