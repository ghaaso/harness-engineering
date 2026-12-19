// Part A arithmetic: line (unchanged), old prediction, queue prediction (lead from F, helpers at F+s), redo under queue (MC).
let seed=12345; const rnd=()=>{seed=(seed*1103515245+12345)%2147483648; return seed/2147483648;};
const q=0.096;
function sim(n,t,P,s,c,qq,runs){ // returns mean post-split makespan incl. final check
  let sum=0; for(let r=0;r<runs;r++){
    const free=[0]; for(let i=1;i<P;i++) free.push(s);
    const queue=[]; for(let i=0;i<n;i++) queue.push(0); // release times
    let done=0, last=0;
    // event loop: repeatedly pick earliest free session, take head job released (redo first)
    const rel=[]; // redo release times (priority)
    let pending=n;
    while(pending>0){
      free.sort((a,b)=>a-b); let x=free[0];
      let start, isRedo=false;
      if(rel.length){ rel.sort((a,b)=>a-b); if(queue.length===0 || rel[0]<=x){ start=Math.max(x,rel[0]); rel.shift(); isRedo=true; } else { start=x; queue.shift(); } }
      else if(queue.length){ start=x; queue.shift(); }
      else { break; }
      const fin=start+(isRedo?t*RHO:t); free[0]=fin; const chk=fin+c;
      if(rnd()<qq){ rel.push(chk); } else { pending--; if(chk>last) last=chk; }
    }
    sum+=last;
  } return sum/runs;
}
let RHO=1;
for (const [lab,W,F,p,c,P,L] of [['hyp 4h tests',7459,180,15,45,10,5.12],['c7 4h tests',9125,187,15,51,10,5.23],['hyp 40m tests',1303,243,7,29,3,1.52],['c7 40m tests',1690,192,5,19,3,1.57]]) {
  const t=(W-F)/p; const row=[];
  for (const rho of [1,0.5,0.25]) { RHO=rho; for (const s of [0,100,210]) { const T=F+sim(p,t,P,s,c,0.096,60000); row.push(`rho${rho} s${s}:${(W/T).toFixed(2)}`);} }
  console.log(lab,'line',L,'|',row.join(' '));
}
