# Source and platform contract axes v1 — audit candidate

This companion to the existing v1 profile schema is a role inventory, not a new language dialect, admission authority or executed conformance claim. See [registry](../contracts/source-platform-roles-v1.json). Preserve legacy profile identifiers until a separately reviewed migration; e.g. graal/javascript/wasm are target implementation or format labels, not canonical source repository identities.

## Separate axes

A result must distinguish the language contract revision; source producer repository and exact commit/tree; compiler execution host; emitted format and target ABI; runtime/adapter identity; platform profile and grants; execution mode (AOT/JIT/interpreted/simulation); and evidence scope. Multiple host targets for one compiler are not independent compilers. The Wasm host/ABI repository currently consumes Rust compiler artifacts; it cannot contribute an independent producer vote solely by running them. A bootstrap compiler compiling Atto-authored source is not self-hosting proof. Realtime is a bootstrap project; HDL is a restricted hardware-lowering subset, not an ordinary actor runtime.

The six platform repositories own integration, not parser or language semantics. Desktop owns native app lifecycle, mobile owns Android/iOS lifecycle and permissions, embedded owns MCU constraints, IoT owns edge/protocol integration, FPGA owns board flows and ASIC owns physical/design signoff. IoT currently has no eponymous v1 profile: require explicit profile selection rather than infer one from a repository name. The mapping is an inventory, not a list of admitted compiler/platform combinations.

## Shared versus target-specific obligations

Portable typing, ownership, evaluation, observable effects and failure classes remain defined by atto-spec. atto-common-source owns shared IR/ABI schemas; this repository owns capability declaration; atto-platform-conformance owns scoped receipts; atto-compilers-parity-testing owns independent differential comparison. Unsupported features must fail closed. Distinguish unsupported profile from not executed and failed execution. Normalize semantic errors without equating unrelated platform ABIs.

Separate guest GC, host GC, bounded allocation/reclamation, compiler AOT, guest AOT and dynamic-code admission. Native Image/NativeAOT alone do not prove zero guest GC or no host GC. The v1 capability table marks Java/.NET zero_guest_gc NOT_APPLICABLE: reconcile that policy with the intended strict guest zero-GC profile in a separately reviewed semantic decision, not by manufacturing a PASS or silently rewriting evidence.

Separate model/RTL simulation, synthesis, timing analysis, board execution, and physical silicon signoff. A successful compile or simulator result cannot certify later stages. Real-time deadline evidence requires a scoped target/scheduler/toolchain and independently qualified bounds; host latency averages are insufficient.

A future receipt schema should bind the complete compiler/runtime/adapter and artifact closure to exact fixture bytes, profile/version, flags, toolchain, run/attempt/job/steps, observed result and negative controls. A candidate receipt is not authenticated until independently checked. Never upgrade zero-step or unassigned-runner CI to PASS.

## Verification

Run `node --test tests/source-platform-roles-v1.test.mjs` for source-only role/coverage checks and negative regressions. These tests do not compile or execute guests, qualify targets, authorize code export, or establish release readiness. All claims in this registry remain AUDIT_CANDIDATE / NOT_EXECUTED.
