//! Distribution intent only. This is never runtime admission or guest certification.
use std::collections::BTreeMap;

const HEADER: &str = "backend\tfeature\tintent\tcore\talloc\tstd";
const COMPONENTS: [&str; 14] = [
    "java", "net", "llvm", "cranelift", "forge", "rust", "rs", "wasm",
    "wasmtime", "js", "hdl", "realtime", "atto", "mini",
];
const FEATURES: [&str; 7] = [
    "actor_runtime", "distributed_computing", "scientific_computing",
    "ml_training", "tenant_vm", "hot_upgrade", "time_series",
];
const INTENTS: [&str; 5] = ["PRIMARY", "SECONDARY", "CONSTRAINED", "DELEGATED", "EXCLUDED"];
const INCLUSIONS: [&str; 4] = ["DEFAULT", "OPT_IN", "DELEGATED", "EXCLUDED"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Entry<'a> { intent: &'a str, layers: [&'a str; 3] }
type Registry<'a> = BTreeMap<(&'a str, &'a str), Entry<'a>>;

fn parse(input: &str) -> Result<Registry<'_>, String> {
    if input.len() > 65_536 || input.contains('\0') || input.contains('\r') {
        return Err("E_LIBRARY_PROFILE: invalid encoding or size".into());
    }
    let mut lines = input.lines();
    if lines.next() != Some(HEADER) {
        return Err("E_LIBRARY_PROFILE: unsupported schema".into());
    }
    let mut entries = BTreeMap::new();
    for (i, line) in lines.enumerate() {
        let r: Vec<_> = line.split('\t').collect();
        if r.len() != 6 || !COMPONENTS.contains(&r[0]) || !FEATURES.contains(&r[1])
            || !INTENTS.contains(&r[2]) || !r[3..].iter().all(|v| INCLUSIONS.contains(v))
        {
            return Err(format!("E_LIBRARY_PROFILE: invalid row {}", i + 2));
        }
        let layers = [r[3], r[4], r[5]];
        let intent = r[2];
        let consistent = match intent {
            "EXCLUDED" => layers == ["EXCLUDED"; 3],
            "DELEGATED" => layers == ["DELEGATED"; 3],
            "CONSTRAINED" => layers.contains(&"OPT_IN") &&
                layers.iter().all(|v| matches!(*v, "OPT_IN" | "EXCLUDED")),
            "PRIMARY" | "SECONDARY" => layers.iter().any(|v| matches!(*v, "DEFAULT" | "OPT_IN")) &&
                !layers.contains(&"DELEGATED"),
            _ => false,
        };
        if !consistent {
            return Err(format!("E_LIBRARY_PROFILE: inconsistent intent at row {}", i + 2));
        }
        // Higher layers may not silently include an excluded or opt-in lower layer.
        fn rank(v: &str) -> u8 {
            match v { "DEFAULT" => 3, "OPT_IN" => 2, "EXCLUDED" => 1, _ => 0 }
        }
        if rank(layers[0]) < rank(layers[1]) || rank(layers[1]) < rank(layers[2]) {
            return Err("E_LIBRARY_PROFILE: inconsistent library layer inclusion".into());
        }
        if r[0] == "mini" && intent != "EXCLUDED" {
            return Err("E_LIBRARY_PROFILE: Mini excludes every listed subsystem".into());
        }
        // Security-sensitive execution and code replacement are never enabled by distribution metadata.
        if matches!(r[1], "tenant_vm" | "hot_upgrade") && layers.contains(&"DEFAULT") {
            return Err("E_LIBRARY_PROFILE: tenant and upgrade features require opt-in".into());
        }
        if entries.insert((r[0], r[1]), Entry { intent, layers }).is_some() {
            return Err("E_LIBRARY_PROFILE: duplicate backend/feature".into());
        }
    }
    for b in COMPONENTS {
        for f in FEATURES {
            if !entries.contains_key(&(b, f)) {
                return Err(format!("E_LIBRARY_PROFILE: missing {b}/{f}"));
            }
        }
        let actor = entries[&(b, "actor_runtime")];
        for f in ["distributed_computing", "tenant_vm", "hot_upgrade"] {
            let dependent = entries[&(b, f)];
            for (a, d) in actor.layers.iter().zip(dependent.layers.iter()) {
                if (*d == "DEFAULT" && *a != "DEFAULT")
                    || (*d == "OPT_IN" && !matches!(*a, "DEFAULT" | "OPT_IN"))
                    || (*d == "DELEGATED" && *a != "DELEGATED")
                {
                    return Err(format!("E_LIBRARY_PROFILE: {b}/{f} requires matching actor layer"));
                }
            }
        }
    }
    Ok(entries)
}

pub(crate) fn check(input: &str) -> Result<usize, String> {
    parse(input).map(|entries| entries.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    const GOOD: &str = include_str!("../profiles/library-feature-profiles-v1.tsv");
    fn mutate(old: &str, new: &str) -> String {
        assert!(GOOD.contains(old), "missing mutation target: {}", old);
        GOOD.replacen(old, new, 1)
    }
    #[test] fn complete_inventory() { assert_eq!(check(GOOD), Ok(98)); }
    #[test] fn mini_all_layers_excluded() {
        let r = parse(GOOD).unwrap();
        for f in FEATURES {
            assert_eq!(r[&("mini", f)].layers, ["EXCLUDED"; 3]);
        }
    }
    #[test] fn specialized_roles_and_delegation() {
        let r = parse(GOOD).unwrap();
        assert_eq!(r[&("llvm", "ml_training")].intent, "PRIMARY");
        assert_eq!(r[&("cranelift", "scientific_computing")].intent, "PRIMARY");
        assert_eq!(r[&("cranelift", "ml_training")].intent, "EXCLUDED");
        for b in ["java", "net"] { assert_eq!(r[&(b, "distributed_computing")].intent, "PRIMARY"); }
        assert_eq!(r[&("wasmtime", "tenant_vm")].layers, ["OPT_IN"; 3]);
        for b in ["rs", "atto"] { assert_eq!(r[&(b, "actor_runtime")].layers, ["DELEGATED"; 3]); }
    }
    #[test] fn duplicate_rejected() {
        assert!(check(&format!("{}{}\n", GOOD, GOOD.lines().nth(1).unwrap())).is_err());
    }
    #[test] fn missing_rejected() {
        let data = GOOD.lines().skip(2).collect::<Vec<_>>().join("\n");
        assert!(check(&format!("{HEADER}\n{data}\n")).is_err());
    }
    #[test] fn unknown_backend_rejected() {
        assert!(check(&mutate("java\tactor_runtime", "unknown\tactor_runtime")).is_err());
    }
    #[test] fn unknown_feature_rejected() {
        assert!(check(&mutate("java\tactor_runtime", "java\tunknown")).is_err());
    }
    #[test] fn unknown_inclusion_rejected() {
        assert!(check(&mutate("PRIMARY\tDEFAULT", "PRIMARY\tPASSED")).is_err());
    }
    #[test] fn mini_cannot_enable_feature() {
        assert!(check(&mutate("mini\tscientific_computing\tEXCLUDED\tEXCLUDED\tEXCLUDED\tEXCLUDED",
            "mini\tscientific_computing\tPRIMARY\tDEFAULT\tDEFAULT\tDEFAULT")).is_err());
    }
    #[test] fn excluded_cannot_include() {
        assert!(check(&mutate("cranelift\tml_training\tEXCLUDED\tEXCLUDED",
            "cranelift\tml_training\tEXCLUDED\tDEFAULT")).is_err());
    }
    #[test] fn delegated_cannot_enable_locally() {
        assert!(check(&mutate("rs\tactor_runtime\tDELEGATED\tDELEGATED",
            "rs\tactor_runtime\tDELEGATED\tDEFAULT")).is_err());
    }
    #[test] fn constrained_cannot_default() {
        assert!(check(&mutate("java\tml_training\tCONSTRAINED\tOPT_IN",
            "java\tml_training\tCONSTRAINED\tDEFAULT")).is_err());
    }
    #[test] fn no_tenant_default() {
        assert!(check(&mutate("wasmtime\ttenant_vm\tPRIMARY\tOPT_IN",
            "wasmtime\ttenant_vm\tPRIMARY\tDEFAULT")).is_err());
    }
    #[test] fn no_upgrade_default() {
        assert!(check(&mutate("forge\thot_upgrade\tPRIMARY\tOPT_IN",
            "forge\thot_upgrade\tPRIMARY\tDEFAULT")).is_err());
    }
    #[test] fn cannot_include_upper_layer_over_excluded_lower() {
        assert!(check(&mutate("java\tscientific_computing\tSECONDARY\tDEFAULT",
            "java\tscientific_computing\tSECONDARY\tEXCLUDED")).is_err());
    }
    #[test] fn dependent_requires_actors() {
        assert!(check(&mutate("java\tactor_runtime\tPRIMARY\tDEFAULT\tDEFAULT\tDEFAULT",
            "java\tactor_runtime\tEXCLUDED\tEXCLUDED\tEXCLUDED\tEXCLUDED")).is_err());
    }
    #[test] fn malformed_header_and_encoding_rejected() {
        assert!(check(&GOOD.replace(HEADER, "unknown")).is_err());
        assert!(check(&GOOD.replace("\n", "\r\n")).is_err());
        assert!(check(&format!("{GOOD}\0")).is_err());
        assert!(check(&"x".repeat(65_537)).is_err());
    }
}
