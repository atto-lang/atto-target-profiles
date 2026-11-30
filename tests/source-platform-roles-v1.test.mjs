import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const load = (path) => readFileSync(new URL('../' + path, import.meta.url), 'utf8');
const contract = JSON.parse(load('contracts/source-platform-roles-v1.json'));
const profileNames = JSON.parse(load('schemas/profile.schema.json')).properties.name.enum;
const sourceIds = [...new Set(load('profiles/compiler-feature-capabilities-v1.tsv').trim().split('\n').slice(1).map(row => row.split('\t')[0]))].sort();

function validate(c) {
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
