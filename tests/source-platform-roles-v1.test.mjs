import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const load = (path) => readFileSync(new URL('../' + path, import.meta.url), 'utf8');
const contract = JSON.parse(load('contracts/source-platform-roles-v1.json'));
const profileNames = JSON.parse(load('schemas/profile.schema.json')).properties.name.enum;
const sourceIds = [...new Set(load('profiles/compiler-feature-capabilities-v1.tsv').trim().split('\n').slice(1).map(row => row.split('\t')[0]))].sort();

const expectedRoles = {
  atto: ['self_hosting_candidate','bootstrap_compiler_not_independent_proof'],
  cranelift: ['native_codegen','independent_compiler_candidate'],
  forge: ['native_engine','independent_compiler_candidate'],
  hdl: ['hardware_lowering','restricted_subset'],
  java: ['managed_host_and_native_aot','independent_compiler_candidate'],
  js: ['javascript_lowering','independent_compiler_candidate'],
  llvm: ['native_codegen','independent_compiler_candidate'],
  net: ['managed_host_and_native_aot','independent_compiler_candidate'],
  realtime: ['realtime_candidate','bootstrap_only'],
  rs: ['wasm_codegen','independent_compiler_candidate'],
  wasm: ['wasm_host_abi','delegated_producer']
};
const expectedPlatforms = {
  asic: [['asic'],'physical_signoff'],
  desktop: [['desktop'],'native_app_execution'],
  embedded: [['embedded'],'device_or_emulator_execution'],
  fpga: [['fpga'],'board_execution'],
  iot: [[], 'explicit_device_profile_required'],
  mobile: [['android','ios'],'device_or_emulator_execution']
};
const expectedRules = [
  'repository_identity_is_not_emission_format',
  'emission_format_is_not_compiler_host',
  'profile_declaration_is_not_evidence',
  'delegated_artifact_is_not_independent_compiler',
  'guest_gc_is_not_host_gc',
  'aot_is_not_zero_gc',
  'simulation_is_not_physical_signoff'
];
const exactKeys = (obj, keys) => assert.deepEqual(Object.keys(obj).sort(), keys.slice().sort());

function validate(c) {
  exactKeys(c, ['schema','status','evidence','source_roles','platform_roles','rules']);
  assert.deepEqual(sourceIds, Object.keys(expectedRoles).sort());
  assert.deepEqual(c.rules.slice().sort(), expectedRules.slice().sort());
  for (const x of c.source_roles) {
    exactKeys(x, ['repository','id','role','independence']);
    assert.deepEqual([x.role,x.independence], expectedRoles[x.id]);
  }
  for (const x of c.platform_roles) {
    exactKeys(x, ['repository','profiles','evidence_kind']);
    const id = x.repository.slice('atto-platform.'.length);
    assert.deepEqual([x.profiles.slice().sort(),x.evidence_kind], expectedPlatforms[id]);
  }
  assert.equal(c.schema, 'atto.source-platform-roles.v1');
  assert.equal(c.status, 'AUDIT_CANDIDATE');
  assert.equal(c.evidence, 'NOT_EXECUTED');
  assert.deepEqual(c.source_roles.map(x => x.id).sort(), sourceIds);
  for (const x of c.source_roles) assert.equal(x.repository, 'atto-source.' + x.id);
  assert.deepEqual(c.platform_roles.map(x => x.repository).sort(), ['asic','desktop','embedded','fpga','iot','mobile'].map(x => 'atto-platform.' + x));
  for (const p of c.platform_roles) {
    assert.equal(new Set(p.profiles).size, p.profiles.length);
    for (const name of p.profiles) assert.ok(profileNames.includes(name));
  }
  const source = (id) => c.source_roles.find(x => x.id === id);
  const platform = (id) => c.platform_roles.find(x => x.repository === 'atto-platform.' + id);
  assert.equal(source('wasm').independence, 'delegated_producer');
  assert.equal(source('atto').independence, 'bootstrap_compiler_not_independent_proof');
  assert.equal(source('realtime').independence, 'bootstrap_only');
  assert.equal(source('hdl').independence, 'restricted_subset');
  assert.equal(platform('asic').evidence_kind, 'physical_signoff');
  assert.equal(platform('fpga').evidence_kind, 'board_execution');
  assert.deepEqual(platform('mobile').profiles.slice().sort(), ['android','ios']);
  assert.deepEqual(platform('iot').profiles, []);
  assert.equal(platform('iot').evidence_kind, 'explicit_device_profile_required');
}

test('audit role registry matches compiler roster and known profile names', () => validate(contract));
const negative = (name, mutate) => test(name, () => {
  const copy = structuredClone(contract);
  mutate(copy);
  assert.throws(() => validate(copy));
});
negative('missing source cannot silently reduce coverage', x => x.source_roles.pop());
negative('duplicate source cannot replace another source', x => x.source_roles[0] = x.source_roles[1]);
negative('Wasm host cannot masquerade as independent compiler', x => x.source_roles.find(r => r.id === 'wasm').independence = 'independent_compiler_candidate');
negative('bootstrap cannot certify self hosting', x => x.source_roles.find(r => r.id === 'atto').independence = 'independent_compiler_candidate');
negative('unknown target profile cannot be inferred from repository suffix', x => x.platform_roles.find(r => r.repository === 'atto-platform.iot').profiles = ['iot']);
negative('simulation cannot replace ASIC signoff', x => x.platform_roles.find(r => r.repository === 'atto-platform.asic').evidence_kind = 'simulation');
negative('metadata must never be promoted to executed evidence', x => x.evidence = 'PASS');
negative('known but wrong profile cannot satisfy platform role', x => x.platform_roles.find(r => r.repository === 'atto-platform.desktop').profiles = ['browser']);
negative('physical board proof cannot be downgraded to simulator output', x => x.platform_roles.find(r => r.repository === 'atto-platform.fpga').evidence_kind = 'simulation');
negative('unknown source role cannot be inserted', x => x.source_roles.find(r => r.id === 'llvm').role = 'wasm_host_abi');
negative('independent producer classification cannot be silently replaced', x => x.source_roles.find(r => r.id === 'rs').independence = 'delegated_producer');
negative('missing evidence separation rule rejected', x => x.rules.pop());
negative('extra claim field rejected', x => x.source_roles[0].guest_certified = true);
negative('missing platform cannot reduce scope', x => x.platform_roles.pop());
negative('duplicate platform cannot substitute another', x => x.platform_roles[0] = x.platform_roles[1]);
