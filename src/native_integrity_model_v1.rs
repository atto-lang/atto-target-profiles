//! Source-free reference tests for native-integrity-evidence-v1.json.
//! No production API, receipt authentication, hardware probe or admission authority.
//! Run: rustc --edition=2021 --test src/native_integrity_model_v1.rs -o /tmp/atto-integrity-model && /tmp/atto-integrity-model
//! The symbolic same-scope variant is an assumption, never a trusted receipt.
#![forbid(unsafe_code)]

#[cfg(test)]
mod model {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Requirement { Required, Optional }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Artifact { Built, Absent, Unknown }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Activation {
        Unknown, Inactive, ActiveUnverified, ActiveVerifiedSameScope,
        ActiveVerifiedOtherScope, Unsupported,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Decision {
        DenyUnverified, EligibleForIndependentAdmission,
        ReportUnverified, ReportVerifiedScopeOnly,
    }

    fn classify(r: Requirement, b: Artifact, a: Activation) -> Decision {
        match (r, b, a) {
            (Requirement::Required, Artifact::Built, Activation::ActiveVerifiedSameScope) =>
                Decision::EligibleForIndependentAdmission,
            (Requirement::Optional, Artifact::Built, Activation::ActiveVerifiedSameScope) =>
                Decision::ReportVerifiedScopeOnly,
            (Requirement::Required, _, _) => Decision::DenyUnverified,
            (Requirement::Optional, _, _) => Decision::ReportUnverified,
        }
    }

    // Pinned copies of contract examples; changes require explicit reconciliation.
    #[test]
    fn published_vectors() {
        let vectors = [
            ("NIE01", Requirement::Required, Artifact::Built, Activation::Unknown, Decision::DenyUnverified),
            ("NIE02", Requirement::Required, Artifact::Absent, Activation::Unknown, Decision::DenyUnverified),
            ("NIE03", Requirement::Required, Artifact::Built, Activation::Inactive, Decision::DenyUnverified),
            ("NIE04", Requirement::Required, Artifact::Built, Activation::ActiveUnverified, Decision::DenyUnverified),
            ("NIE05", Requirement::Required, Artifact::Built, Activation::ActiveVerifiedSameScope, Decision::EligibleForIndependentAdmission),
            ("NIE06", Requirement::Required, Artifact::Built, Activation::ActiveVerifiedOtherScope, Decision::DenyUnverified),
            ("NIE07", Requirement::Optional, Artifact::Built, Activation::Unknown, Decision::ReportUnverified),
            ("NIE08", Requirement::Optional, Artifact::Absent, Activation::Unsupported, Decision::ReportUnverified),
            ("NIE09", Requirement::Optional, Artifact::Built, Activation::ActiveVerifiedSameScope, Decision::ReportVerifiedScopeOnly),
            ("NIE10", Requirement::Required, Artifact::Built, Activation::Unsupported, Decision::DenyUnverified),
            ("NIE11", Requirement::Required, Artifact::Unknown, Activation::ActiveVerifiedSameScope, Decision::DenyUnverified),
            ("NIE12", Requirement::Optional, Artifact::Unknown, Activation::ActiveVerifiedOtherScope, Decision::ReportUnverified),
        ];
        assert_eq!(vectors.len(), 12);
        for (id, r, b, a, expected) in vectors {
            let actual = classify(r, b, a);
            assert_eq!(actual, expected, "{id}");
            println!("\nATTO_NIE_VECTOR\t{id}\t{r:?}\t{b:?}\t{a:?}\t{actual:?}");
        }
    }

    #[test]
    fn exhaustive_symbolic_domain() {
        let mut counts = [0u32; 4];
        for r in [Requirement::Required, Requirement::Optional] {
            for b in [Artifact::Built, Artifact::Absent, Artifact::Unknown] {
                for a in [
                    Activation::Unknown, Activation::Inactive, Activation::ActiveUnverified,
                    Activation::ActiveVerifiedSameScope, Activation::ActiveVerifiedOtherScope,
                    Activation::Unsupported,
                ] {
                    let d = classify(r, b, a);
                    // Independent oracle: both evidence predicates are necessary.
                    let sufficient = b == Artifact::Built && a == Activation::ActiveVerifiedSameScope;
                    match d {
                        Decision::DenyUnverified => { assert_eq!(r, Requirement::Required); assert!(!sufficient); counts[0] += 1; }
                        Decision::EligibleForIndependentAdmission => { assert_eq!(r, Requirement::Required); assert!(sufficient); counts[1] += 1; }
                        Decision::ReportUnverified => { assert_eq!(r, Requirement::Optional); assert!(!sufficient); counts[2] += 1; }
                        Decision::ReportVerifiedScopeOnly => { assert_eq!(r, Requirement::Optional); assert!(sufficient); counts[3] += 1; }
                    }
                }
            }
        }
        assert_eq!(counts, [17, 1, 17, 1]);
    }
}
