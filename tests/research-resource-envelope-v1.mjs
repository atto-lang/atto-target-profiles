// Research draft: Explore compositional resource budgets for bounded cleanup and task scopes
// Automatic resource analysis research; separate abstract allocation/work bounds from wall-clock WCET. Finite acyclic composition with explicit repeat bound.
// Host-only finite oracle; NOT guest/compiler/runtime evidence or a general proof.
// Run: node tests/research-resource-envelope-v1.mjs
(function suite(){
 const check=(v,m)=>{if(!v)throw Error(m)};
 const max=65535n;const safe=n=>typeof n==="bigint"&&n>=0n&&n<=max;
 function compose(nodes){let work=0n,peak=0n;for(const n of nodes){if(!n||typeof n.parallel!=="boolean"||!safe(n.count)||!safe(n.work)||!safe(n.live))return null;work+=n.count*n.work;const concurrent=n.parallel?n.count*n.live:(n.count===0n?0n:n.live);if(concurrent>peak)peak=concurrent;if(!safe(work)||!safe(peak))return null;}return {work,peak};}
 const node={count:4n,work:3n,live:5n,parallel:false};
 const s=compose([node,node]);check(s.work===24n&&s.peak===5n,"serial composition");
 check(compose([{...node,parallel:true}]).peak===20n,"parallel charge");
 check(compose([{...node,count:65535n}])===null,"overflow fails closed");
 check(compose([{...node,count:null}])===null,"unknown repeat");
 check(compose([{...node,count:0n}]).peak===0n,"zero repetitions");
 check(compose([{...node,work:-1n}])===null,"negative budget");
 // Independently simulate one unit of work and live allocation at a time.
 // Two sequential stages, each either serial or simultaneous, no escaped resources.
 const opts=[];
 for(let count=0n;count<=3n;count++)for(let work=0n;work<=2n;work++)for(let live=0n;live<=2n;live++)for(const parallel of [false,true])opts.push({count,work,live,parallel});
 function simulate(nodes){
  let work=0n,peak=0n,live=0n;
  for(const n of nodes){
   for(let i=0n;i<n.count;i++){
    for(let j=0n;j<n.work;j++)work++;
    for(let j=0n;j<n.live;j++){live++;if(live>peak)peak=live}
    if(!n.parallel)live=0n;
   }
   live=0n;
  }
  return {work,peak};
 }
 let pairs=0;
 for(const a of opts)for(const b of opts){
  const nodes=[a,b],got=compose(nodes),want=simulate(nodes);
  check(got&&got.work===want.work&&got.peak===want.peak,"resource composition mismatch");pairs++;
 }
 check(pairs===5184,"pair census");
 check(compose([{...node,parallel:"false"}])===null,"ambiguous scheduling mode");
 check(compose([null])===null,"missing node");
 check(compose([{count:65535n,work:1n,live:1n,parallel:true}]).peak===65535n,"inclusive bound");
 check(compose([{count:65535n,work:1n,live:1n,parallel:true},{count:1n,work:1n,live:0n,parallel:false}])===null,"accumulated overflow");
 console.log(JSON.stringify({resource_pair_comparisons:pairs,evidence:"finite_host_model_only"}));
})();
console.log("host model assertions passed");
