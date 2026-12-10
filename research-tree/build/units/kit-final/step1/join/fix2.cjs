const fs=require('fs');let s=fs.readFileSync('texts.mjs','utf8');
s=s.replace("let final=st.v;\n  if(had==='not had') final='not had';",
"let final=st.v;\n  const fk0=keys.map(k=>F[k]);\n  if(fk0.length && fk0.every(f=>f.files.length===1 && f.files[0].ext==='pdf' && f.files[0].text_chars==null && f.files[0].bytes<5000)){ final='not had'; rule='the folder holds one PDF of under 5 KB with no text layer (a challenge page, INDEX-CHECK line 77): not a text'; }\n  else if(had==='not had') final='not had';");
fs.writeFileSync('texts.mjs',s);
