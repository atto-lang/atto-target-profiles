// Research draft: Explore compositional resource budgets for bounded cleanup and task scopes
// Automatic resource analysis research; separate abstract allocation/work bounds from wall-clock WCET. Finite acyclic composition with explicit repeat bound.
// Host-only finite oracle; NOT guest/compiler/runtime evidence or a general proof.
// Run: node tests/research-resource-envelope-v1.mjs
(function suite(){
 const check=(v,m)=>{if(!v)throw Error(m)};
 const max=65535n;const safe=n=>typeof n==="bigint"&&n>=0n&&n<=max;
 function compose(nodes){let work=0n,peak=0n;for(const n of nodes){if(!safe(n.count)||!safe(n.work)||!safe(n.live))return null;work+=n.count*n.work;const concurrent=n.parallel?n.count*n.live:(n.count===0n?0n:n.live);if(concurrent>peak)peak=concurrent;if(!safe(work)||!safe(peak))return null;}return {work,peak};}
 const node={count:4n,work:3n,live:5n,parallel:false};
 const s=compose([node,node]);check(s.work===24n&&s.peak===5n,"serial composition");
 check(compose([{...node,parallel:true}]).peak===20n,"parallel charge");
 check(compose([{...node,count:65535n}])===null,"overflow fails closed");
 check(compose([{...node,count:null}])===null,"unknown repeat");
 check(compose([{...node,count:0n}]).peak===0n,"zero repetitions");
 check(compose([{...node,work:-1n}])===null,"negative budget");
})();
console.log("host model assertions passed");
