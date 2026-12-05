// Research prototype; NOT normative or guest evidence.
// Automatic amortized resource analysis and exception-aware resource bounds; Jan Hoffmann research, https://www.cs.cmu.edu/~janh/
// Complement atto-coverage.rs#33 and legacy oreslang-static-analysis.rs#3; this toy bound algebra is not WCET, a certificate format or a profile policy change.
// Run: node research/2026-12/path-resource-bound.mjs
function test(){
 const assert=(v,m)=>{if(!v)throw Error(m)};
 const max=(a,b)=>a>b?a:b;
 const bound=t=>{switch(t.kind){case "cost":if(typeof t.n!=="bigint"||t.n<0n)throw Error("cost");return t.n;case "seq":return bound(t.a)+bound(t.b);case "choice":return max(bound(t.a),bound(t.b));case "repeat":if(typeof t.n!=="bigint"||t.n<0n)throw Error("unbounded");return t.n*bound(t.body);default:throw Error("unsupported");}};
 const paths=t=>{switch(t.kind){case "cost":return [t.n];case "seq":return paths(t.a).flatMap(a=>paths(t.b).map(b=>a+b));case "choice":return [...paths(t.a),...paths(t.b)];case "repeat":{let r=[0n];for(let i=0n;i<t.n;i++)r=r.flatMap(a=>paths(t.body).map(b=>a+b));return r;}default:throw Error("unsupported");}};
 const leaves=[0n,1n,2n,3n].map(n=>({kind:"cost",n}));let terms=[...leaves];for(const a of leaves)for(const b of leaves)for(const kind of ["seq","choice"])terms.push({kind,a,b});
 let cases=0;for(const t of terms)for(let n=0n;n<=4n;n++){const x={kind:"repeat",n,body:t};assert(bound(x)===paths(x).reduce(max,0n),"bound");cases++}
 let rejected=false;try{bound({kind:"repeat",n:null,body:leaves[0]})}catch{rejected=true}assert(rejected,"unknown loop count");
 return {cases,scope:"finite additive resource algebra with bounded repeat; no exceptions, hardware or WCET"};
}
console.log(JSON.stringify(test()));
