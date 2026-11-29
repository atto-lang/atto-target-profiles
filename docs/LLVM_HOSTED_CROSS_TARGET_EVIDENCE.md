# LLVM hosted cross-target evidence correction

The historical [run 46110460123](https://github.com/sportsync-co/atto-ci/actions/runs/46110460123/job/140872647862) executed a real cross-matrix job, but the job failed. Its log reports 133 matching successfully linked fixtures for each of AMD64, ARM64, i686 and ARMv7, with 47 C actor-runtime links, GNU IR triples and musl link targets. It reports 144 host-admitted fixtures, 120 host-rejected and six unlinked host-admitted cases. The job ended with exit 1. This is partial evidence, not a passing full-corpus or GNU-link qualification.

Six reported host-link failures:

- tests/fixtures/atto_parity_syntax/import_fnc/math.atto
- tests/fixtures/atto_parity_syntax/import_fnc/parity.atto
- tests/fixtures/class-explicit-array-constructor.atto
- tests/fixtures/core_baremetal/app.atto
- tests/fixtures/native-class-string/copy-option-v1.atto
- tests/fixtures/telemetry-hybrid.atto

Conservatively mark the four hosted LLVM emission rows experimental pending a fresh exact-tree passing matrix. Preserve the independent heap32 evidence and all other backends. Do not infer that all six failures are compiler defects: fixture entrypoint/link-mode admission and runtime linkage require separate diagnosis. No build profile, actor heap, or compiler execution authorization changes.
