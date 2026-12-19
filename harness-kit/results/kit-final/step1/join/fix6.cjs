const fs=require('fs');
let s=fs.readFileSync('report-map.mjs','utf8');
s=s.replace("const ocls=o=>{o=String(o).toLowerCase(); if(/^yes/","const ocls=o=>{o=String(o).toLowerCase(); if(/^not said/.test(o)) return 'not said'; if(/^yes/");
s=s.replace("const fs_=fieldsOf((Array.isArray(t.fields)?t.fields.join('; '):t.fields)+' '+t.rests_on);","const fs_=fieldsOf(Array.isArray(t.fields)?t.fields.join('; '):t.fields);");
s=s.replace("const fs_=fieldsOf(v.field+' '+v.rests_on);","const fs_=fieldsOf(v.field);");
s=s.replace("const tcSettled=TC.filter(t=>!/^not settled/i.test(t.v3)).length;","const tcSettled=TC.filter(t=>!/^not settled/i.test(t.v3)).length; const tcPart=TC.filter(t=>!/^not settled/i.test(t.v3)&&/not settled|not named|left open|not stated|unsettled|no rule/i.test(t.v3)).map(t=>t.id);");
s=s.replace("w(`Settled in v3 by the reader's reading: ${tcSettled} of ${TC.length}; \\`not settled in v3\\`: ${TC.length-tcSettled}.`);",
 "w(`Every one of the ${TC.length} places has a v3 decision line that the reader T3 sets against it (${tcSettled} of ${TC.length}; \\`not settled in v3\\`: ${TC.length-tcSettled}). In ${tcPart.length} of them (${tcPart.join(', ')}) the reader's cell says a part of the competition is not named or not settled in v3; read the cell.`);");
s=s.replace("Transfer statements (T rows, 167) counted by `opened` per field named in the row","Transfer statements (T rows, 167) counted by `opened` per field named in the row's `fields` cell");
s=s.replace("Then v3\\'s rests-on (V rows, 56) the same way, by the field v3 names.","Then v3\\'s rests-on (V rows, 56) the same way, by the field v3 names in the `field` cell.");
fs.writeFileSync('report-map.mjs',s);
