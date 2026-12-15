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
