//! Reference reachability model for distribution policy, not a compiler or binary-size proof.
use std::collections::{BTreeMap,BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode { Strict, Conservative }
#[derive(Clone, Debug)]
struct Node<'a> { edges: Vec<&'a str>, dynamic: bool }

fn closure<'a>(graph: &BTreeMap<&'a str,Node<'a>>, roots: &[&'a str], mode: Mode)
    -> Result<BTreeSet<&'a str>,String> {
    if graph.len()>65_536 || roots.len()>65_536 || graph.values().map(|n|n.edges.len()).sum::<usize>()>262_144 {
        return Err("reachability budget exceeded".into());
    }
    // Validate the complete graph before pruning; an invalid dead edge is not a proof.
    for node in graph.values() { for edge in &node.edges {
        if !graph.contains_key(edge) { return Err(format!("unresolved semantic edge: {edge}")); }
    }}
    // Validate every root before a conservative early return can hide a bad root.
    for root in roots { if !graph.contains_key(root) { return Err(format!("unknown root: {root}")); } }
    let mut seen=BTreeSet::new();
    let mut pending=roots.to_vec();
    while let Some(id)=pending.pop() {
        let n=graph.get(id).ok_or_else(||format!("unknown root: {id}"))?;
        if !seen.insert(id) { continue; }
        if n.dynamic {
            match mode {
                Mode::Strict => return Err(format!("unbounded dynamic reachability: {id}")),
                // Unknown dynamic targets may reach every node. The graph and roots
                // were validated above; return the conservative top exactly once.
                Mode::Conservative => return Ok(graph.keys().copied().collect()),
            }
        }
        pending.extend(n.edges.iter().copied());
    }
    Ok(seen)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn graph<'a>() -> BTreeMap<&'a str,Node<'a>> {
        [("main",vec!["math","drop_guard","init","dispatch"],false),
         ("math",vec!["numeric"],false),("numeric",vec![],false),
         ("drop_guard",vec!["cleanup"],false),("cleanup",vec![],false),
         ("init",vec![],false),("dispatch",vec!["callback"],false),("callback",vec![],false),
         ("theatre",vec!["actor"],false),("actor",vec![],false),
         ("ml",vec!["tensor"],false),("tensor",vec![],false),
         ("reflect",vec![],true),("exported",vec![],false)]
            .into_iter().map(|(id,edges,dynamic)|(id,Node{edges,dynamic})).collect()
    }
    #[test] fn full_sdk_does_not_root_unused_modules() {
        let g=graph();
        let live=closure(&g,&["main"],Mode::Strict).unwrap();
        assert_eq!(live,BTreeSet::from(["main","math","numeric","drop_guard","cleanup","init","dispatch","callback"]));
        for dead in ["theatre","actor","ml","tensor","reflect"] { assert!(!live.contains(dead)); }
    }
    #[test] fn exported_abi_root_survives() { assert!(closure(&graph(),&["main","exported"],Mode::Strict).unwrap().contains("exported")); }
    #[test] fn unresolved_reflection_fails_strict() { assert!(closure(&graph(),&["main","reflect"],Mode::Strict).is_err()); }
    #[test] fn unresolved_reflection_keeps_all_conservatively() {
        let g=graph(); assert_eq!(closure(&g,&["reflect"],Mode::Conservative).unwrap().len(),g.len());
    }
    #[test] fn unknown_root_rejected() { assert!(closure(&graph(),&["missing"],Mode::Strict).is_err()); }
    #[test] fn dangling_dead_edge_rejected() {
        let mut g=graph();g.get_mut("ml").unwrap().edges.push("missing");
        assert!(closure(&g,&["main"],Mode::Strict).is_err());
    }
    #[test] fn cyclic_graph_terminates() {
        let mut g=graph();g.get_mut("numeric").unwrap().edges.push("math");
        assert_eq!(closure(&g,&["main"],Mode::Strict).unwrap().len(),8);
    }

    #[test] fn conservative_does_not_hide_invalid_root() {
        assert!(closure(&graph(),&["missing","reflect"],Mode::Conservative).is_err());
    }

    // Independent Boolean fixed-point oracle, not the worklist implementation.
    // Exhaustive finite domain: 2^9 directed graphs, 2^3 root sets,
    // 2^3 dynamic masks, two modes, including self loops and empty roots.
    #[test] fn exhaustive_three_node_fixed_point_equivalence() {
        const IDS: [&str;3]=["a","b","c"];
        let mut cases=0;
        for edge_mask in 0u16..512 {
            for root_mask in 0u8..8 {
                for dynamic_mask in 0u8..8 {
                    let mut g=BTreeMap::new();
                    for i in 0..3 {
                        let edges=(0..3).filter(|&j|edge_mask & (1u16<<(i*3+j))!=0).map(|j|IDS[j]).collect();
                        g.insert(IDS[i],Node{edges,dynamic:dynamic_mask & (1u8<<i)!=0});
                    }
                    let roots:Vec<_>=(0..3).filter(|&i|root_mask&(1u8<<i)!=0).map(|i|IDS[i]).collect();
                    let mut live=root_mask;
                    // At most three strict increases of a three-bit set.
                    for _ in 0..3 {
                        let old=live;
                        for i in 0..3 { for j in 0..3 {
                            if old&(1u8<<i)!=0 && edge_mask&(1u16<<(i*3+j))!=0 { live|=1u8<<j; }
                        }}
                    }
                    for mode in [Mode::Strict,Mode::Conservative] {
                        let actual=closure(&g,&roots,mode);
                        if live&dynamic_mask!=0 && mode==Mode::Strict { assert!(actual.is_err()); }
                        else {
                            let expected_mask=if live&dynamic_mask!=0 {7} else {live};
                            let expected:BTreeSet<_>=(0..3).filter(|&i|expected_mask&(1u8<<i)!=0).map(|i|IDS[i]).collect();
                            assert_eq!(actual.unwrap(),expected,"edges={edge_mask} roots={root_mask} dynamic={dynamic_mask} mode={mode:?}");
                        }
                        cases+=1;
                    }
                }
            }
        }
        assert_eq!(cases,65_536);
    }
}
