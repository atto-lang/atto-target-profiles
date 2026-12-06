import test from 'node:test';
import assert from 'node:assert/strict';

// Serialized reference only: two slots, generation ceiling 2, abstract byte
// charges. Physical drop and token authenticity are assumptions, not proofs.
function step(s, a, mutation = '') {
  const old = s.slots[a.slot];
  const deny = () => s;
  let next;
  if (a.op === 'reserve') {
    if (old.phase !== 'free' || old.gen === 2 || a.bytes > s.cap - s.used) return deny();
    next = { phase: 'reserved', gen: old.gen + 1, bytes: a.bytes };
  } else {
    if (old.gen !== a.gen && mutation !== 'ignore-generation') return deny();
    const rules = { allocate: ['reserved','backed'], abort: ['reserved','dropped'], drop: ['backed','dropped'], refund: ['dropped','free'] };
    const [from,to] = rules[a.op];
    if (old.phase !== from && !(mutation === 'early-refund' && a.op === 'refund' && old.phase === 'backed')) return deny();
    next = { ...old, phase: to, bytes: to === 'free' ? 0 : old.bytes };
  }
  const slots = s.slots.slice(); slots[a.slot] = next;
  return { ...s, slots, used: s.used - old.bytes + next.bytes };
}
function explore() {
  const root = {cap:3,used:0,slots:Array.from({length:2},()=>({phase:'free',gen:0,bytes:0}))};
  const key = s => JSON.stringify(s);
  const work = [root], seen = new Set([key(root)]);
  const actions = [];
  for (let slot=0;slot<2;slot++) {
    for (const bytes of [1,2,3]) actions.push({op:'reserve',slot,bytes});
    for (const op of ['allocate','abort','drop','refund']) for (let gen=0;gen<=2;gen++) actions.push({op,slot,gen});
  }
  let transitions=0, stale=0, duplicates=0, refunds=0, abaWitness=0, earlyWitness=0;
  for (let cursor=0;cursor<work.length;cursor++) {
    const s=work[cursor];
    for (const a of actions) {
      const old=s.slots[a.slot], t=step(s,a), n=t.slots[a.slot];
      transitions++;
      assert.equal(t.used,t.slots.reduce((sum,x)=>sum+x.bytes,0));
      assert.ok(t.used>=0 && t.used<=t.cap);
      for (const x of t.slots) assert.ok(x.phase==='free' ? x.bytes===0 : x.bytes>0);
      assert.deepEqual(t.slots[1-a.slot],s.slots[1-a.slot]);
      if (a.op!=='reserve' && a.gen!==old.gen) {
        assert.equal(t,s); stale++;
        if (step(s,a,'ignore-generation')!==s) abaWitness++;
      }
      if (a.op==='refund' && old.phase!=='dropped') {
        assert.equal(t,s); duplicates++;
        if (step(s,a,'early-refund')!==s) earlyWitness++;
      }
      if (t.used<s.used) {
        assert.equal(a.op,'refund'); assert.equal(old.phase,'dropped');
        assert.equal(s.used-t.used,old.bytes); assert.equal(n.phase,'free');
        assert.equal(step(t,a),t); refunds++;
      }
      if (a.op==='reserve' && old.gen===2) assert.equal(t,s);
      if (!seen.has(key(t))) { seen.add(key(t)); work.push(t); }
    }
  }
  assert.ok(abaWitness>0 && earlyWitness>0 && refunds>0);
  return {states:seen.size,transitions,stale,duplicates,refunds,abaWitness,earlyWitness};
}
test('bounded generational reservation ledger preserves accounting and release order',()=>{
  const result=explore(); console.log(JSON.stringify(result));
  assert.ok(result.states>1 && result.transitions===result.states*30);
});
