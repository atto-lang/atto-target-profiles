> **AI agent instructions (organization-wide):** Before working on code, issues, or pull requests, read and follow the [organization `AGENTS.md`](https://github.com/atto-lang/.github/blob/main/AGENTS.md), including its **merge-first stealth-development policy**. Honor any repository-local `AGENTS.md`, explicit holds, and GitHub-enforced rules.

# atto-target-profiles

Target platform profiles, runtime capabilities, and portability constraints for AttoLang.

## Naming migration and language authority

This repository is maintained at [atto-lang/atto-target-profiles](https://github.com/atto-lang/atto-target-profiles); use `https://github.com/atto-lang/atto-target-profiles.git` for Git remotes and canonical `.atto` source examples. The normative language contract is [atto-spec](https://github.com/atto-lang/atto-spec), with executable guest evidence tracked by [atto-platform-conformance](https://github.com/atto-lang/atto-platform-conformance). Follow current ownership, borrowing, effects, actor, and syntax rules there; do not infer implemented features from a README or unexecuted CI.

## Purpose

Declare supported backend/host capabilities and explicit unsupported target combinations.

## Repository responsibilities

- Keep interfaces, schemas, and behavior documented in a backend-neutral form where applicable.
- Use test fixtures and reproducible evidence to distinguish proposed behavior from implemented behavior.
- Record breaking changes, migration notes, and dependencies on other AttoLang components.

## Validation

Validation should rely on checked-in tests and exact-commit CI results. When reporting parity, distinguish **passed**, **failed**, **unsupported**, and **not executed**. Avoid inferring guest-runtime support from host-only tests.

## Status and development

This README records the intended role of this repository; it is not a claim of feature completeness. Consult the source tree and workflow files for actual implementation and verified build commands. Contributions should preserve compatibility with the canonical language contract.

## Ecosystem

- [AttoLang](https://github.com/atto-lang)
- [Language specification](https://github.com/atto-lang/atto-spec)
- [Cross-platform conformance](https://github.com/atto-lang/atto-platform-conformance)

## Repository ownership and contribution routing

**Belongs here:** Machine-readable target profiles, backend capability names, supported host/ABI combinations, memory constraints and explicit exclusions.

**Belongs elsewhere:** Device drivers belong in atto-platform.*; compiler implementers enforce the profiles inside atto-source.*; language semantics remain in atto-spec.

**Security and portability boundary:** Profiles are declarations, not proof: require conformance receipts for feature support and fail-closed capability admission on unsupported targets.

AttoLang is the canonical project name; new source, examples and documentation use `.atto` and the `atto-lang` repository organization. This README defines scope, not feature readiness.

**Acceptance:** name the exact source SHA/tree, runtime/toolchain, positive and negative checks and execution receipt before claiming support. Host-only tests and empty CI steps do not prove guest execution.

## Migration history and maintainer safeguards

The archived predecessor is [ores-truffle-oreslang/oreslang-target-profiles](https://github.com/ores-truffle-oreslang/oreslang-target-profiles). This repository is the canonical AttoLang home; do not describe the migration as an ID-preserving GitHub transfer without independently verified evidence. Historical `.ores` fixtures and legacy CLI/package identifiers remain compatibility inputs; new source uses `.atto`. Preserve pinned source identities until their dependent evidence is regenerated.

[atto-lang](https://github.com/atto-lang) owns the language, compiler, runtime, targets and conformance; [atto-co](https://github.com/atto-co) is separately scoped to hosted control planes, deployment, tenancy and billing. A future transfer or carve-out requires owner authorization and security review. Verify repository ID, exact tree/history, access, branch rules, open work, releases, workflows/runners, secrets/environments, packages, webhooks/Apps, Pages, deploy keys and consumers. Preserve private-source boundaries and rollback readiness.

Historical planning: [coordination issue #26](https://github.com/ores-truffle-oreslang/.github/issues/26) and [migration runbook #25](https://github.com/ores-truffle-oreslang/.github/pull/25). After an authorized transfer, recheck identity/history, restore controls, update dependencies and execute exact-head tests. Empty job steps are NOT_EXECUTED; host-only checks do not prove guest parity, zero-GC, AOT or production readiness.

## AOT release envelope candidate (host-only)

`src/aot-release-envelope.mjs` checks that an independently gathered release
candidate declares an exact compiler commit/tree/binary, platform-native
format/triple, artifact digest, bound guest output, and three distinct successful
compile/link/guest-execution steps with a runner and run attempt. Run the
source-only negative regressions with `npm test`.

Passing this schema only returns `STRUCTURAL_CANDIDATE_ONLY`. It does **not**
authenticate caller-supplied workflow IDs, execute a native binary, prove that
a GitHub job was stepful, establish provenance, or certify Linux/Windows/macOS.
A trusted release publisher must independently read live job/step and binary
identities, compare the complete immutable artifact closure, confirm reviewer
and protected-branch policy, then execute the actual target application.

## Machine-readable backend capability inventory (Rust-only, draft)

The architecture matrix is [published on main](https://github.com/atto-lang/.github/blob/main/docs/compiler-feature-matrix.md). The new `profiles/compiler-feature-capabilities-v1.tsv` records all 11 backend components and 10 common features (110 rows), with distinct `soft_real_time` and `hard_real_time`. The `intent` field is an architectural responsibility designation, not demonstrated support. The `outcome` field uses `PASSED`, `FAILED`, `UNSUPPORTED` or `NOT_EXECUTED`; **all 110 initial entries are NOT_EXECUTED because no authenticated guest receipts have been imported.**

The draft's unmerged Python-only reference validator and Python tests are replaced by `src/capability_matrix.rs`, a dependency-free Rust schema validator and 15 Rust tests. CI uses `rustc --edition=2021 --test src/capability_matrix.rs` and runs the compiled checker on the TSV. This is a deliberate migration from the draft's unused JSON v1 prototype to TSV v1, not a claim of historical data-format compatibility.

The Rust tool enforces complete inventory coverage, no duplicate or unknown backend/feature/intent, and fail-closed execution metadata. A synthetic hash string can satisfy **structural** validation; it is *not* proof of compiled guest execution. Only `atto-platform-conformance` may provide independently authenticated execution receipts. This repository's checks are host-model only; no actual Atto guest is compiled or run here.

The candidate hybrid actor-memory evidence matrix lives in `contracts/hybrid-actor-memory-v1.json`, outside the authority-bearing `profiles/` registry. It does not grant runtime capabilities or certify execution.

## Proposed freestanding library modes

[Freestanding target modes v1](contracts/freestanding-target-modes-v1.json) defines strict core-only, allocator-explicit, and hosted-standard-library profiles. The [declaration validator](src/freestanding-modes.mjs) rejects forbidden libraries, host services, missing allocators, unknown capabilities, and forged execution evidence. Run `node --test tests/freestanding-modes.test.mjs` to execute the host-only negative matrix. This does not compile or execute any Atto guest and does **not** establish bare-metal backend parity; it complements the capability inventory PR #3 and complements `atto-spec` PR #42.


## Library feature distribution registry v1

[`profiles/library-feature-profiles-v1.tsv`](profiles/library-feature-profiles-v1.tsv) is the proposed machine-readable **distribution intent** for all 14 source components, separate from the legacy 110-row execution-evidence inventory. It covers seven feature families (98 entries; 294 layer decisions). It neither changes the older inventory schema nor claims guest implementation. The existing architecture matrix in [organization policy](https://github.com/atto-lang/.github/blob/main/docs/compiler-feature-matrix.md) remains the role reference; the new table specializes library distribution.

Each row has a unique `backend, feature` pair, a design `intent` and independent `core, alloc, std` inclusion columns:

| Intent | Meaning |
| --- | --- |
| PRIMARY | Lead implementation and optimization target |
| SECONDARY | Shared supported target, once implemented and qualified |
| CONSTRAINED | Restricted subset or opt-in target profile only |
| DELEGATED | Resolve against an explicitly selected producer/codegen target and execution host; unresolved means unavailable |
| EXCLUDED | Outside this distribution's supported scope |

| Inclusion | Meaning |
| --- | --- |
| DEFAULT | Intended module family in the eligible standard distribution, not automatic linkage or a runtime permission |
| OPT_IN | Requires a separately selected qualified target/profile and explicit feature request |
| DELEGATED | No local admission decision; resolve against the actual compatible target/host |
| EXCLUDED | No module family in that layer; reject feature-dependent code at the relevant admission boundary |

These are logical family names, not assertions that modules of those names exist. A target-specific profile may restrict a default further (freestanding modes, architecture, OS, host ABI, strict AOT, hard real-time, etc.), never broaden exclusions. Select the intersection of the distribution intent, target requirements, transitive import/effect closure, and independently verified implementation evidence; absent or unresolved evidence grants no capability. In particular `DEFAULT` never authorizes a host call, tenant operation or implicit dynamic loading, and unused libraries need not be linked into a guest.

| Feature | core (no OS, no implicit allocation) | alloc (OS-independent) | std (host-dependent) |
| --- | --- | --- | --- |
| actor_runtime | identities/types/contracts | mailboxes and owned state structures | scheduling, supervision and lifecycle |
| distributed_computing | protocol/identity contracts | serialization and membership data | Theatre, Ensemble, Proxy actors and transport |
| scientific_computing | units, fixed-size math | dynamic matrices and numerical structures | simulation, parallel computation and device bridges |
| ml_training | numeric and tensor-shape contracts | tensors, graphs and gradients | training execution, devices and checkpoint I/O |
| tenant_vm | isolation and capability types | quota/accounting structures | qualified tenant lifecycle and guest execution |
| hot_upgrade | version compatibility contracts | migration data structures | qualified replacement and lifecycle |
| time_series | typed samples and fixed-size views | owned series and windows | streaming, storage and execution |

LLVM leads AI/ML training and batch scientific computation; Cranelift leads rapid scientific and engineering iteration without the ML training suite. Java and .NET lead distributed services. Forge leads adaptive actor execution and dynamic upgrades. Wasmtime leads isolated guest hosting; neither its role nor a Java/Rust/native tenant designation certifies isolation. The Rust native engine is assurance-focused; `.rs` is the shared portable producer, `.wasm` and `.wasmtime` are hosts, and `.atto` delegates to its eventual selected code-generation target. HDL has a constrained core-only scientific subset; real-time eligibility is subject to explicit timing/resource qualification. Mini has none of the seven families in any layer, but ordinary numeric primitives and ordinary collections remain part of the base language. GPU training dependencies and specialized scientific packages need not be bundled in every guest artifact.

Tenant execution and hot upgrades are always opt-in or excluded/delegated. Sealed guest AOT cannot fall back to JIT or dynamic source compilation; precompiled replacement requires its own qualified profile. Distributed computing, tenant actors and actor upgrades require the corresponding actor library layer. The registry does not authenticate evidence or implement any compiler-side admission, isolation, hot replacement, or ABI. `atto-platform-conformance` owns separately authenticated target- and feature-specific receipts; the existing evidence inventory remains unchanged. New families have no imported receipts here and are **NOT_EXECUTED**, not certified or automatically unsupported.

Validate using the existing dependency-free Rust entry point:

```sh
rustc --edition=2021 --test src/capability_matrix.rs -o /tmp/atto-capability-tests
/tmp/atto-capability-tests
rustc --edition=2021 src/capability_matrix.rs -o /tmp/atto-capability-check
/tmp/atto-capability-check --library-check profiles/library-feature-profiles-v1.tsv
```

The checker requires exact coverage, rejects unknown or duplicate entries, validates layer ordering, Mini exclusions, delegation consistency and actor prerequisites, and never emits a certification. Existing `--check` and `--summary` remain backward-compatible. Future work: migrate the evidence inventory under its own versioned schema to cover the new component/feature combinations and target tuples; consume this registry in compiler import/admission and library packaging tests; add further independent feature families (inference, GPU, ontology, formal verification) in a deliberate schema revision rather than treating training as inference or a capability as proof.


## Universal library ecosystem and distribution intent v2

**Supersedes v1 distribution intent** above for new consumers; the seven-family v1 table and 110-row evidence inventory remain unchanged for existing readers. In particular, v1's Cranelift ML exclusion is not a v2 exclusion: portable CPU training is a compatibility target, not a verified implementation.

- [Feature catalog](profiles/feature-catalog-v2.tsv): 48 independent capabilities, category, kind, dependency edges and forbidden execution modes.
- [Backend distribution intent](profiles/backend-distributions-v2.tsv): 14 components × 48 capabilities = 672 planning entries. Specialization, default bundling, maximum intent and evidence are independent. All evidence fields are NOT_EXECUTED.
- [Minimal artifact policy](contracts/minimal-artifact-policy-v1.json): proposed release requirements, semantic roots and exact-artifact evidence.

`BUNDLED` means the module family is intended in the default SDK, not a link root or runtime authorization. `NOT_BUNDLED` plus `COMPATIBLE` means a portable optional import is a design target. `CONDITIONAL` requires target/provider qualification; `DELEGATED` requires a concrete compatible producer/host pair. `EXCLUDED` is an official distribution restriction, not a ban on ordinary user algorithms. `NOT_LIBRARY` means a compiler or deployment capability, not an importable package. The maximum intent is an upper-bound planning matrix, not an actual compatibility resolver or a guarantee that all features coexist. The `hot_upgrade` row refers to dynamic in-process replacement; separately qualified precompiled process replacement is not prohibited by the sealed-AOT restriction. Dynamic instrumentation here means runtime code mutation, not passive telemetry.

The next resolver must compute the intersection of target tuple (producer, host, OS, architecture, ABI, execution mode), transitive module requirements, effects, provider availability and authenticated evidence. Default SDK selection must be independent of linkage. Profiles: minimal, default, custom, full and freestanding; full means all mutually compatible qualified modules, not all runtime/compiler capabilities. The canonical module/provider schema and actual module paths must be reconciled with common-source and the package resolver before becoming authoritative. Portable Atto implementations should lead; specialized providers must satisfy identical contracts and never silently weaken safety, numeric or timing guarantees. Resolve and pin provider identity and version/hash; do not fetch arbitrary dependencies implicitly. No feature declaration grants runtime permissions.

### Small binaries are a release requirement

Installing the full SDK must not make an application link the full SDK. Resolve imports and effects, then compute semantic reachability from actual entry points, exports, required initialization, destruction/cleanup, dispatch, generic specializations, callbacks and reflection/upgrade roots. Prune unreachable code and data, specialize reachable generic code, eliminate unused provider and runtime components, then use backend-native section/linker pruning. Importing a module is not itself a blanket root; effectful initialization must be preserved. Unknown dynamic reachability must be conservatively retained or rejected in strict builds. A sealed AOT guest must not carry an implicit JIT fallback. Hardware synthesis resource pruning is separate from source-level semantic reachability.

The reference Rust reachability tests demonstrate graph semantics only, not actual Atto compiler behavior. For release evidence, compile the same fixture with minimal and full SDKs, compare reference and shaken execution, inspect reachable and dead semantic IDs and artifact sections, record exact sizes and target-specific budgets. Include positive optional imports, unused heavy libraries, dynamic roots, callbacks and cleanup. Never use a universal byte threshold or claim binary savings from model counts. This extends [target profile issue #16](https://github.com/atto-lang/atto-target-profiles/issues/16) and [conformance issue #152](https://github.com/atto-lang/atto-platform-conformance/issues/152); it does not close either issue.

```sh
rustc --edition=2021 --test src/capability_matrix.rs -o /tmp/atto-capability-tests
/tmp/atto-capability-tests
rustc --edition=2021 src/capability_matrix.rs -o /tmp/atto-capability-check
/tmp/atto-capability-check --distribution-check profiles/backend-distributions-v2.tsv
/tmp/atto-capability-check --distribution-summary
```

The summary counts bundled and optional-compatible library/runtime families, plus conditional/delegated/excluded capabilities; compatible non-library capabilities are not counted as optional libraries. The existing v1 checks remain supported. Compiler consumption, target-specific provider resolution, package manifests and actual artifact-size/guest conformance remain implementation work.

The test-only portable resolver model exercises deterministic transitive import closure, layer ordering, dependency cycle rejection, Mini exclusion, execution-mode restrictions and capability-qualified provider choice. Provider qualification flags in its fixtures are synthetic inputs, not receipts. The model does not authorize capabilities, ship a package resolver, or establish guest support.

### Planning CLI

`capability_matrix --distribution-plan cranelift sealed_aot custom ml_training` computes the transitive feature closure from the checked-in v2 inventory. Select `default`, `maximum`, or `custom` and modes `general`, `sealed_aot`, `hard_realtime`, `sealed_aot+hard_realtime`. Default and maximum are library/runtime root sets; custom may also query compiler and target capabilities. Maximum is a planning upper bound including conditional and delegated rows, not a jointly executable distribution. The strongest unresolved dependency restriction propagates to its parents; every row remains NOT_EXECUTED. Successful process exit means a report was produced, not that the plan is admitted. Provider selection and concrete target qualification remain separate. Exhaustive single-root differential verification covers 14 × 4 × 48 = 2688 combinations.
