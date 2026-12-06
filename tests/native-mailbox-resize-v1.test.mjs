import test from 'node:test';
import assert from 'node:assert/strict';

// Finite host oracle: serial resize transaction, unit-size slots, no escaped
// references or concurrent mutators. Not a runtime implementation or WCET proof.
function resize(s, next, policy, copied) {
  const deny = () => ({changed:false,state:s,peak:s.other+s.capacity});
  if (policy!=="adaptive" || s.closed || next===s.capacity ||
      !Number.isSafeInteger(next) || next<1 || next<s.queue.length ||
      next>s.budget-s.other-s.capacity) return deny();
  // Old and new buffers coexist during a copy. Publish only after success.
  const peak=s.other+s.capacity+next;
  if (!copied) return {changed:false,state:s,peak};
  return {changed:true,state:{...s,capacity:next,queue:s.queue.slice()},peak};
}
function checkResize() {
  const eq=(a,b,m)=>{if(JSON.stringify(a)!==JSON.stringify(b))throw Error(m);};
  let cases=0,committed=0,rolledBack=0,rejected=0;
  for(let cap=1;cap<=4;cap++)for(let len=0;len<=cap;len++)for(let mask=0;mask<2**len;mask++)
  for(let other=0;other<=4;other++)for(let budget=cap+other;budget<=12;budget++)
  for(let next=0;next<=5;next++)for(const closed of [false,true])for(const policy of ["adaptive","fixed"])for(const copied of [false,true]){
    const queue=Array.from({length:len},(_,i)=>(mask>>i)&1);
    const s={capacity:cap,queue,closed,other,budget};
    const before=JSON.stringify(s);
    // Independent slot ledger: reserve one slot at a time before publication.
    const ledger=Array.from({length:budget},(_,i)=>i<other+cap?"held":"free");
    let attempted=policy==="adaptive"&&!closed&&next>=1&&next!==cap&&next>=len;
    if(attempted){
      for(let i=0;i<next;i++){const free=ledger.indexOf("free");if(free<0){attempted=false;break;}ledger[free]="new";}
    }
    const got=resize(s,next,policy,copied);
    const wantCommit=attempted&&copied;
    eq(got.changed,wantCommit,"decision");
    eq(got.state,wantCommit?{...s,capacity:next}:s,"FIFO or rollback");
    eq(got.peak,attempted?other+cap+next:other+cap,"peak");
    if(got.peak>budget||JSON.stringify(s)!==before)throw Error("budget or input mutation");
    if(wantCommit)committed++;else if(attempted)rolledBack++;else rejected++;
    cases++;
  }
  const s={capacity:4,queue:[0,1,0],closed:false,other:1,budget:8};
  // A final-size-only guard wrongly permits temporary overcommit: 1+4+4>8.
  eq(resize(s,3,"adaptive",true).changed,true,"exact peak limit");
  eq(resize({...s,budget:7},3,"adaptive",true).changed,false,"transient double charge");
  eq(resize(s,2,"adaptive",true).changed,false,"would discard queued messages");
  return {cases,committed,rolledBack,rejected};
}
test('adaptive mailbox resize conserves FIFO and transient resource budget',()=>assert.deepEqual(checkResize(),{"cases":103200,"committed":2750,"rolledBack":2750,"rejected":97700}));
