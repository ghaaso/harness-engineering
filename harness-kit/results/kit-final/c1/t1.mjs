import {rows} from "./resolve.mjs";
for(const x of rows.filter(x=>!x.chars||x.archive||x.pdf_only))console.log(x.id,x.chars,x.tokens,x.size_basis,x.archive_entries,x.on_disk)
