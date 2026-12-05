# Draft: backend-switch compatibility receipt

A backend switch is allowed only for a declared common feature profile. Compare source revision, compiler revision, execution mode (JVM, native AOT, JIT, Wasm guest), host ABI and capabilities, integer/float semantics, actor scheduling guarantees and serialization version. Do not silently substitute host emulation or widen permission flags.

## Proposed receipt fields
profile_id, profile_revision, source_tree, compiler_tree, runtime_version, mode, feature_ids, required_capabilities, provided_capabilities, unsupported_features, conformance_receipt_ids, artifact_digest. Exact profile compatibility requires no missing mandatory feature/capability and no unapproved additional capability. Resource metrics are external benchmark results, not proof of compatibility.

## Gate cases
Reject unknown feature IDs, incompatible wire versions, Wasm host mismatch, missing AOT evidence, expanded filesystem permissions and unexecuted required guest tests. Allow explicitly documented platform-specific behavior only when the application does not require portable equivalence for that behavior. Coordinate with atto-platform-conformance and atto-benchmarks. Draft contract only.
