//! Planning registry only. No admission, provider qualification or guest evidence.
use std::collections::{BTreeMap, BTreeSet};
const BACKENDS: [&str; 14] = ["java","net","llvm","cranelift","forge","rust","rs","wasm","wasmtime","js","hdl","realtime","atto","mini"];
const CATALOG: &str = include_str!("../profiles/feature-catalog-v2.tsv");
const MATRIX: &str = include_str!("../profiles/backend-distributions-v2.tsv");
const C_HEADER: &str = "feature\tcategory\tkind\trequires\tforbidden_modes";
const M_HEADER: &str = "backend\tfeature\tspecialization\tdefault_distribution\tmaximum_intent\tevidence";
const MINI_ALLOWED: [&str; 12] = ["native_aot","pgo","static_instrumentation","incremental_compilation","simd","capability_permissions","resource_quotas","formal_verification","hard_real_time","soft_real_time","embedded","bare_metal"];
const SENSITIVE: [&str; 6] = ["tenant_vm","untrusted_actors","hot_upgrade","adaptive_scheduling","gpu_compute","dynamic_instrumentation"];

fn rows<'a>(input: &'a str, header: &str, width: usize) -> Result<Vec<Vec<&'a str>>, String> {
    if input.len() > 262_144 || input.contains('\0') || input.contains('\r') { return Err("invalid registry encoding or size".into()); }
    let mut lines = input.lines();
    if lines.next() != Some(header) { return Err("unknown registry schema".into()); }
    lines.map(|line| {
        let r: Vec<_> = line.split('\t').collect();
        if r.len() != width || r.iter().any(|v| v.is_empty()) { Err("invalid registry row".into()) } else { Ok(r) }
    }).collect()
}
fn list(s: &str) -> impl Iterator<Item=&str> { s.split(',').filter(|v| *v != "-") }
fn id(s: &str) -> bool { !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') }
fn visit<'a>(f: &'a str, catalog: &BTreeMap<&'a str, Vec<&'a str>>, active: &mut BTreeSet<&'a str>, done: &mut BTreeSet<&'a str>) -> Result<(), String> {
    if done.contains(f) { return Ok(()); }
    if !active.insert(f) { return Err(format!("feature dependency cycle: {f}")); }
    let r = catalog.get(f).ok_or_else(|| format!("unknown dependency: {f}"))?;
    for d in list(r[3]) { visit(d, catalog, active, done)?; }
    active.remove(f); done.insert(f); Ok(())
}
fn validate(c: &str, m: &str) -> Result<usize, String> {
    let mut catalog = BTreeMap::new();
    for r in rows(c,C_HEADER,5)? {
        if !id(r[0]) || !["actor","distributed","compiler","science","assurance","platform"].contains(&r[1])
            || !["library","runtime","compiler","target"].contains(&r[2])
            || list(r[4]).any(|v| !["sealed_aot","hard_realtime"].contains(&v))
            || list(r[3]).any(|v| !id(v)) { return Err("invalid feature declaration".into()); }
        if catalog.insert(r[0],r).is_some() { return Err("duplicate feature".into()); }
    }
    if catalog.len()!=48 { return Err("expected 48 catalog features".into()); }
    let mut done=BTreeSet::new();
    for f in catalog.keys() { visit(f,&catalog,&mut BTreeSet::new(),&mut done)?; }
    for f in ["jit","optimizing_jit","adaptive_recompilation","dynamic_instrumentation","hot_upgrade"] {
        let r=catalog.get(f).ok_or("missing execution constraint feature")?;
        if !list(r[4]).any(|v| v=="sealed_aot") || !list(r[4]).any(|v| v=="hard_realtime") { return Err("missing execution mode restriction".into()); }
    }
    let mut matrix=BTreeMap::new();
    for r in rows(m,M_HEADER,6)? {
        let feature=catalog.get(r[1]).ok_or("unknown feature")?;
        if !BACKENDS.contains(&r[0]) || !["PRIMARY","SECONDARY","CONSTRAINED","DELEGATED","NONE"].contains(&r[2])
            || !["BUNDLED","NOT_BUNDLED","NOT_LIBRARY","DELEGATED"].contains(&r[3])
            || !["COMPATIBLE","CONDITIONAL","DELEGATED","EXCLUDED"].contains(&r[4]) || r[5]!="NOT_EXECUTED" {
            return Err("invalid distribution or unverified evidence claim".into());
        }
        if (r[4]=="EXCLUDED")!=(r[2]=="NONE") || (r[4]=="DELEGATED")!=(r[2]=="DELEGATED")
            || (r[4]=="DELEGATED")!=(r[3]=="DELEGATED") { return Err("inconsistent intent".into()); }
        let library=matches!(feature[2],"library"|"runtime");
        if r[4]!="DELEGATED" && (r[3]=="NOT_LIBRARY")==library { return Err("compiler capability is not a library bundle".into()); }
        if r[3]=="BUNDLED" && (r[4]!="COMPATIBLE" || SENSITIVE.contains(&r[1])) { return Err("unsafe or incompatible default bundle".into()); }
        if r[0]=="mini" && !MINI_ALLOWED.contains(&r[1]) && r[4]!="EXCLUDED" { return Err("Mini subsystem exclusion".into()); }
        if matrix.insert((r[0],r[1]),r).is_some() { return Err("duplicate backend/feature".into()); }
    }
    for b in BACKENDS { for (f,feature) in &catalog {
        let r=matrix.get(&(b,*f)).ok_or_else(||format!("missing {b}/{f}"))?;
        for d in list(feature[3]) {
            let dep=matrix.get(&(b,d)).ok_or("missing dependency row")?;
            if (r[4]=="COMPATIBLE" && dep[4]!="COMPATIBLE")
                || (r[4]=="CONDITIONAL" && dep[4]=="EXCLUDED")
                || (r[3]=="BUNDLED" && dep[3]!="BUNDLED") {
                return Err(format!("dependency closure violation {b}/{f} -> {d}"));
            }
        }
    }}
    Ok(matrix.len())
}
pub(crate) fn check(m: &str) -> Result<usize,String> { validate(CATALOG,m) }
pub(crate) fn summary() -> Result<String,String> {
    check(MATRIX)?;
    let mut out=String::from("PLANNING_ONLY_NOT_CERTIFIED\nbackend\tbundled\toptional_compatible\tconditional\tdelegated\texcluded\n");
    let data=rows(MATRIX,M_HEADER,6)?;
    for b in BACKENDS {
        let mut counts=[0;5];
        for r in data.iter().filter(|r|r[0]==b) {
            match (r[3],r[4]) {
                ("BUNDLED",_)=>counts[0]+=1,
                ("NOT_BUNDLED","COMPATIBLE")=>counts[1]+=1,
                (_,"CONDITIONAL")=>counts[2]+=1,
                (_,"DELEGATED")=>counts[3]+=1,
                (_,"EXCLUDED")=>counts[4]+=1,
                _=>{}
            }
        }
        out.push_str(&format!("{b}\t{}\t{}\t{}\t{}\t{}\n",counts[0],counts[1],counts[2],counts[3],counts[4]));
    }
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn complete() { assert_eq!(check(MATRIX),Ok(672)); }
    #[test] fn optional_training() { assert!(MATRIX.contains("cranelift\tml_training\tCONSTRAINED\tNOT_BUNDLED\tCOMPATIBLE\tNOT_EXECUTED")); }
    #[test] fn no_fake_pass() { assert!(check(&MATRIX.replacen("NOT_EXECUTED","PASSED",1)).is_err()); }
    #[test] fn no_duplicate() { assert!(check(&format!("{MATRIX}{}\n",MATRIX.lines().nth(1).unwrap())).is_err()); }
    #[test] fn no_missing() { assert!(check(&MATRIX.lines().take(672).collect::<Vec<_>>().join("\n")).is_err()); }
    #[test] fn no_mini_theatre() { assert!(check(&MATRIX.replace("mini\tatto_theatre\tNONE\tNOT_BUNDLED\tEXCLUDED","mini\tatto_theatre\tSECONDARY\tNOT_BUNDLED\tCOMPATIBLE")).is_err()); }
    #[test] fn no_tenant_default() { assert!(check(&MATRIX.replace("java\ttenant_vm\tPRIMARY\tNOT_BUNDLED\tCONDITIONAL","java\ttenant_vm\tPRIMARY\tBUNDLED\tCOMPATIBLE")).is_err()); }
    #[test] fn no_missing_dependency() { assert!(check(&MATRIX.replace("java\tsupervision\tPRIMARY\tBUNDLED\tCOMPATIBLE","java\tsupervision\tNONE\tNOT_BUNDLED\tEXCLUDED")).is_err()); }
    #[test] fn no_cycle() { assert!(validate(&CATALOG.replace("actor_runtime\tactor\truntime\t-","actor_runtime\tactor\truntime\tatto_theatre"),MATRIX).is_err()); }
    #[test] fn no_jit_in_sealed_aot() { assert!(validate(&CATALOG.replace("jit\tcompiler\tcompiler\t-\tsealed_aot,hard_realtime","jit\tcompiler\tcompiler\t-\thard_realtime"),MATRIX).is_err()); }
    #[test] fn summary_is_not_certification() { assert!(summary().unwrap().starts_with("PLANNING_ONLY_NOT_CERTIFIED")); }
}

#[cfg(test)]
mod candidate_tests {
    use super::*;
    const MODULES: &str=include_str!("../contracts/portable-module-candidates-v1.tsv");
    const PROVIDERS: &str=include_str!("../contracts/portable-provider-candidates-v1.tsv");
    const MH: &str="module\tlayer\tfeature\tdependencies\trequires";
    const PH: &str="module\tprovider\trequires\tqualification";
    fn candidates(modules: &str, providers: &str) -> Result<(),String> {
        let features: BTreeSet<_>=rows(CATALOG,C_HEADER,5)?.into_iter().map(|r|r[0]).collect();
        let mut m=BTreeMap::new();
        let rank=|l| match l { "core"=>Some(0), "alloc"=>Some(1), "std"=>Some(2), _=>None };
        for r in rows(modules,MH,5)? {
            if rank(r[1]).is_none() || !r[0].starts_with(&format!("{}/",r[1])) || !features.contains(r[2]) {
                return Err("invalid candidate module".into());
            }
            if m.insert(r[0],r).is_some() { return Err("duplicate candidate module".into()); }
        }
        for r in m.values() { for d in list(r[3]) {
            let dep=m.get(d).ok_or("missing candidate dependency")?;
            if rank(dep[1])>rank(r[1]) { return Err("lower layer depends on upper layer".into()); }
        }}
        let mut seen=BTreeSet::new();
        for r in rows(providers,PH,4)? {
            if !m.contains_key(r[0]) || !id(r[1]) || r[3]!="NOT_EXECUTED" || !seen.insert((r[0],r[1])) {
                return Err("invalid or unqualified provider claim".into());
            }
        }
        Ok(())
    }
    #[test] fn portable_candidates_structurally_valid() { assert!(candidates(MODULES,PROVIDERS).is_ok()); }
    #[test] fn no_upper_layer_dependency() {
        assert!(candidates(&MODULES.replace("core/numeric\tcore\tscientific_computing\t-","core/numeric\tcore\tscientific_computing\tstd/theatre"),PROVIDERS).is_err());
    }
    #[test] fn no_fake_provider_qualification() { assert!(candidates(MODULES,&PROVIDERS.replacen("NOT_EXECUTED","PASSED",1)).is_err()); }
    #[test] fn no_missing_provider_module() { assert!(candidates(MODULES,&PROVIDERS.replacen("alloc/matrix","alloc/missing",1)).is_err()); }
}

#[cfg(test)]
mod resolver_model {
    // A pure host-side planning model, never grants runtime permissions.
    use std::collections::{BTreeMap, BTreeSet};
    #[derive(Clone, Debug)]
    struct Module<'a> {
        deps: &'a [&'a str],
        needs: &'a [&'a str],
        forbidden: &'a [&'a str],
        mini: bool,
        layer: u8,
    }
    #[derive(Clone, Debug)]
    struct Provider<'a> {
        module: &'a str,
        name: &'a str,
        needs: &'a [&'a str],
        forbidden: &'a [&'a str],
        priority: u8,
        // Synthetic model input, NOT authenticated execution evidence.
        qualified: bool,
    }
    fn resolve<'a>(
        modules: &BTreeMap<&'a str, Module<'a>>,
        providers: &[Provider<'a>],
        imports: &[&'a str],
        caps: &BTreeSet<&str>,
        modes: &BTreeSet<&str>,
        mini: bool,
        max_layer: u8,
    ) -> Result<BTreeMap<&'a str, &'a str>, &'static str> {
        if modules.len() > 1024 || imports.len() > 1024 || providers.len() > 4096 || max_layer > 2 {
            return Err("model bounds");
        }
        let mut provider_ids = BTreeSet::new();
        for p in providers {
            if !modules.contains_key(p.module) || !provider_ids.insert((p.module,p.name)) {
                return Err("invalid provider identity");
            }
        }
        let mut required = BTreeSet::new();
        let mut pending: BTreeSet<_> = imports.iter().copied().collect();
        while let Some(id) = pending.pop_first() {
            if !required.insert(id) { continue; }
            let m = modules.get(id).ok_or("unknown module")?;
            if m.layer > max_layer || (mini && !m.mini) ||
                m.needs.iter().any(|c| !caps.contains(c)) ||
                m.forbidden.iter().any(|c| modes.contains(c)) {
                return Err("module incompatible");
            }
            for dep in m.deps {
                let d = modules.get(dep).ok_or("unknown dependency")?;
                if d.layer > m.layer { return Err("upward dependency"); }
                if !required.contains(dep) { pending.insert(dep); }
            }
        }
        // A dependency cycle is not an initialization order. Kahn-style
        // elimination on the bounded reachable graph must remove all nodes.
        let mut remaining = required.clone();
        while !remaining.is_empty() {
            let ready: Vec<_> = remaining.iter().copied().filter(|id|
                modules[id].deps.iter().all(|d| !remaining.contains(d))).collect();
            if ready.is_empty() { return Err("dependency cycle"); }
            for id in ready { remaining.remove(id); }
        }
        let mut plan = BTreeMap::new();
        for id in required {
            let best = providers.iter().filter(|p| p.module == id && p.qualified &&
                p.needs.iter().all(|c| caps.contains(c)) &&
                p.forbidden.iter().all(|m| !modes.contains(m)))
                .min_by_key(|p| (p.priority,p.name)).ok_or("no qualified provider")?;
            plan.insert(id,best.name);
        }
        Ok(plan)
    }

    fn fixture() -> (BTreeMap<&'static str, Module<'static>>, Vec<Provider<'static>>) {
        let modules = BTreeMap::from([
            ("core/math",Module{deps:&[],needs:&["int64"],forbidden:&[],mini:true,layer:0}),
            ("alloc/matrix",Module{deps:&["core/math"],needs:&["allocator"],forbidden:&[],mini:false,layer:1}),
            ("std/ml",Module{deps:&["alloc/matrix"],needs:&[],forbidden:&[],mini:false,layer:2}),
            ("std/hot",Module{deps:&[],needs:&["hot"],forbidden:&["sealed_aot"],mini:false,layer:2}),
        ]);
        let providers = vec![
            Provider{module:"core/math",name:"portable",needs:&[],forbidden:&[],priority:1,qualified:true},
            Provider{module:"alloc/matrix",name:"portable",needs:&[],forbidden:&[],priority:2,qualified:true},
            Provider{module:"alloc/matrix",name:"simd",needs:&["simd"],forbidden:&[],priority:1,qualified:true},
            Provider{module:"std/ml",name:"cpu",needs:&[],forbidden:&[],priority:2,qualified:true},
            Provider{module:"std/ml",name:"gpu",needs:&["gpu"],forbidden:&[],priority:1,qualified:false},
            Provider{module:"std/hot",name:"dynamic",needs:&["hot"],forbidden:&["sealed_aot"],priority:1,qualified:true},
        ];
        (modules,providers)
    }
    #[test] fn optional_import_resolves_without_unrelated_runtime() {
        let (m,p)=fixture();
        let caps=BTreeSet::from(["allocator","int64","simd","gpu"]);
        let plan=resolve(&m,&p,&["std/ml"],&caps,&BTreeSet::new(),false,2).unwrap();
        assert_eq!(plan,BTreeMap::from([("core/math","portable"),("alloc/matrix","simd"),("std/ml","cpu")]));
        assert!(!plan.contains_key("std/hot"));
    }
    #[test] fn deterministic_and_capability_monotone_for_successful_plans() {
        let (m,mut p)=fixture();
        let modes=BTreeSet::new();
        let caps=BTreeSet::from(["allocator","int64"]);
        let roots=["std/ml","core/math"];
        let a=resolve(&m,&p,&roots,&caps,&modes,false,2).unwrap();
        p.reverse();
        let b=resolve(&m,&p,&["core/math","std/ml","std/ml"],&caps,&modes,false,2).unwrap();
        assert_eq!(a,b);
        let more=BTreeSet::from(["allocator","int64","simd"]);
        let c=resolve(&m,&p,&roots,&more,&modes,false,2).unwrap();
        assert_eq!(a.keys().collect::<Vec<_>>(),c.keys().collect::<Vec<_>>());
        assert_eq!(c["alloc/matrix"],"simd");
    }
    #[test] fn exclusions_apply_to_transitive_dependencies() {
        let (mut m,p)=fixture();
        m.get_mut("std/ml").unwrap().mini=true;
        let caps=BTreeSet::from(["allocator","int64","hot"]);
        assert!(resolve(&m,&p,&["std/ml"],&caps,&BTreeSet::new(),true,2).is_err());
        assert!(resolve(&m,&p,&["std/ml"],&caps,&BTreeSet::new(),false,1).is_err());
        assert!(resolve(&m,&p,&["std/hot"],&caps,&BTreeSet::from(["sealed_aot"]),false,2).is_err());
    }
    #[test] fn missing_capability_or_provider_rejects() {
        let (m,mut p)=fixture();
        assert!(resolve(&m,&p,&["std/ml"],&BTreeSet::from(["int64"]),&BTreeSet::new(),false,2).is_err());
        p.iter_mut().filter(|p|p.module=="std/ml").for_each(|p|p.qualified=false);
        assert!(resolve(&m,&p,&["std/ml"],&BTreeSet::from(["allocator","int64","gpu"]),&BTreeSet::new(),false,2).is_err());
    }
    #[test] fn cycles_and_upward_edges_reject() {
        let (mut m,p)=fixture();
        m.get_mut("core/math").unwrap().deps=&["core/math"];
        let caps=BTreeSet::from(["int64","allocator"]);
        assert_eq!(resolve(&m,&p,&["core/math"],&caps,&BTreeSet::new(),false,2),Err("dependency cycle"));
        m.get_mut("core/math").unwrap().deps=&["alloc/matrix"];
        assert_eq!(resolve(&m,&p,&["core/math"],&caps,&BTreeSet::new(),false,2),Err("upward dependency"));
    }
    #[test] fn duplicate_provider_identity_rejects_even_with_different_priority() {
        let (m,mut p)=fixture();
        let mut dup=p[0].clone();dup.priority=0;p.push(dup);
        assert_eq!(resolve(&m,&p,&["core/math"],&BTreeSet::from(["int64"]),&BTreeSet::new(),false,2),Err("invalid provider identity"));
    }
}

 // Deterministic planning only: no target/provider evidence or runtime authorization.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum PlanStatus { CompatibilityIntent, Conditional, Delegated, Excluded, ModeForbidden }
impl PlanStatus {
    fn label(self) -> &'static str {
        match self {
            Self::CompatibilityIntent=>"COMPATIBILITY_INTENT",
            Self::Conditional=>"CONDITIONAL_UNQUALIFIED",
            Self::Delegated=>"DELEGATED_UNRESOLVED",
            Self::Excluded=>"EXCLUDED",
            Self::ModeForbidden=>"MODE_FORBIDDEN",
        }
    }
}

struct PlanCatalog<'a> {
    features: BTreeMap<&'a str, Vec<&'a str>>,
    matrix: BTreeMap<(&'a str,&'a str),Vec<&'a str>>,
}
impl<'a> PlanCatalog<'a> {
    fn new(c: &'a str, m: &'a str) -> Result<Self,String> {
        validate(c,m)?;
        Ok(Self {
            features:rows(c,C_HEADER,5)?.into_iter().map(|r|(r[0],r)).collect(),
            matrix:rows(m,M_HEADER,6)?.into_iter().map(|r|((r[0],r[1]),r)).collect(),
        })
    }
    fn plan(&self, backend: &str, mode: &str, distribution: &str, requested: &[&str])
        -> Result<(BTreeSet<&'a str>, BTreeMap<&'a str, PlanStatus>),String> {
        if !BACKENDS.contains(&backend) || requested.len()>48 {
            return Err("unknown backend or too many requested features".into());
        }
        let modes: &[&str]=match mode {
            "general"=>&[],
            "sealed_aot"=>&["sealed_aot"],
            "hard_realtime"=>&["hard_realtime"],
            "sealed_aot+hard_realtime"=>&["sealed_aot","hard_realtime"],
            _=>return Err("unknown execution mode".into()),
        };
        let mut roots=BTreeSet::new();
        match distribution {
            "default"|"maximum" => {
                if !requested.is_empty() { return Err("explicit requests require custom distribution".into()); }
                for (&id,f) in &self.features {
                    if !matches!(f[2],"library"|"runtime") { continue; }
                    let r=&self.matrix[&(backend,id)];
                    if (distribution=="default" && r[3]=="BUNDLED")
                        || (distribution=="maximum" && r[4]!="EXCLUDED") {
                        roots.insert(id);
                    }
                }
            }
            "custom" => {
                for &id in requested {
                    let (&canonical,_)=self.features.get_key_value(id).ok_or_else(||format!("unknown feature: {id}"))?;
                    roots.insert(canonical);
                }
            }
            _=>return Err("unknown distribution".into()),
        }
        let mut plan=BTreeMap::new();
        for &root in &roots { self.status(backend,root,modes,&mut plan); }
        Ok((roots,plan))
    }
    fn status(&self,backend:&str,id:&'a str,modes:&[&str],memo:&mut BTreeMap<&'a str,PlanStatus>)->PlanStatus {
        if let Some(s)=memo.get(id) { return *s; }
        let f=&self.features[id];
        let mut status=if list(f[4]).any(|m|modes.contains(&m)) { PlanStatus::ModeForbidden } else {
            match self.matrix[&(backend,id)][4] {
                "COMPATIBLE"=>PlanStatus::CompatibilityIntent,
                "CONDITIONAL"=>PlanStatus::Conditional,
                "DELEGATED"=>PlanStatus::Delegated,
                _=>PlanStatus::Excluded,
            }
        };
        // Validated finite acyclic catalog; the strongest unresolved restriction
        // propagates through every transitive dependency. Never certify a plan.
        for d in list(f[3]) { status=status.max(self.status(backend,d,modes,memo)); }
        memo.insert(id,status);
        status
    }
}

pub(crate) fn plan_report(backend:&str,mode:&str,distribution:&str,requested:&[&str])->Result<String,String> {
    let c=PlanCatalog::new(CATALOG,MATRIX)?;
    let (roots,plan)=c.plan(backend,mode,distribution,requested)?;
    let mut out=format!("PLANNING_ONLY_NOT_CERTIFIED\nbackend={backend} mode={mode} distribution={distribution}\nfeature\tselection\tstatus\tevidence\n");
    for (id,status) in plan {
        let selected=if roots.contains(id) {"ROOT"} else {"DEPENDENCY"};
        out.push_str(&format!("{id}\t{selected}\t{}\tNOT_EXECUTED\n",status.label()));
    }
    Ok(out)
}

#[cfg(test)]
mod plan_tests {
    use super::*;
    #[test] fn optional_training_closure() {
        let s=plan_report("cranelift","sealed_aot","custom",&["ml_training"]).unwrap();
        assert!(s.contains("ml_training\tROOT\tCOMPATIBILITY_INTENT\tNOT_EXECUTED"));
        assert!(s.contains("automatic_differentiation\tDEPENDENCY"));
        assert!(!s.contains("atto_theatre"));
    }
    #[test] fn restrictions_and_delegation_propagate() {
        let c=PlanCatalog::new(CATALOG,MATRIX).unwrap();
        assert_eq!(c.plan("mini","general","custom",&["atto_theatre"]).unwrap().1["atto_theatre"],PlanStatus::Excluded);
        assert_eq!(c.plan("forge","sealed_aot","custom",&["optimizing_jit"]).unwrap().1["optimizing_jit"],PlanStatus::ModeForbidden);
        assert_eq!(c.plan("rs","general","custom",&["ml_training"]).unwrap().1["ml_training"],PlanStatus::Delegated);
    }
    #[test] fn reject_unknown_inputs() {
        for (b,m,d,r) in [("fake","general","custom",vec![]),("java","unknown","custom",vec![]),
            ("java","general","unknown",vec![]),("java","general","default",vec!["ml_training"]),
            ("java","general","custom",vec!["unknown"])] {
            assert!(plan_report(b,m,d,&r).is_err());
        }
    }
    #[test] fn deterministic_custom_plan() {
        let a=plan_report("llvm","general","custom",&["ml_training","atto_theatre"]).unwrap();
        let b=plan_report("llvm","general","custom",&["atto_theatre","ml_training","ml_training"]).unwrap();
        assert_eq!(a,b);
    }
    #[test] fn default_is_subset_of_maximum_roots() {
        let c=PlanCatalog::new(CATALOG,MATRIX).unwrap();
        for backend in BACKENDS {
            for mode in ["general","sealed_aot","hard_realtime","sealed_aot+hard_realtime"] {
                let (d,_)=c.plan(backend,mode,"default",&[]).unwrap();
                let (m,_)=c.plan(backend,mode,"maximum",&[]).unwrap();
                assert!(d.is_subset(&m));
            }
        }
    }
    #[test] fn exhaustive_single_root_closure_and_status_oracle() {
        let c=PlanCatalog::new(CATALOG,MATRIX).unwrap();
        let mut cases=0;
        for backend in BACKENDS { for mode in ["general","sealed_aot","hard_realtime","sealed_aot+hard_realtime"] {
            for &root in c.features.keys() {
                let (_,plan)=c.plan(backend,mode,"custom",&[root]).unwrap();
                // Independent iterative saturation; no recursion or planner status helper.
                let mut live=BTreeSet::from([root]);
                loop {
                    let next:BTreeSet<_>=live.iter().copied().chain(live.iter().flat_map(|id|list(c.features[id][3]))).collect();
                    if live==next {break;} live=next;
                }
                assert_eq!(plan.keys().copied().collect::<BTreeSet<_>>(),live);
                let mut rank=0;
                for &id in &live {
                    let r=match c.matrix[&(backend,id)][4] {"COMPATIBLE"=>0,"CONDITIONAL"=>1,"DELEGATED"=>2,_=>3};
                    let forbidden=list(c.features[id][4]).any(|m|mode.split('+').any(|v|v==m));
                    rank=rank.max(if forbidden {4} else {r});
                }
                assert_eq!(plan[&root] as u8,rank);
                cases+=1;
            }
        }}
        assert_eq!(cases,2688);
    }
}
