import { readFileSync } from 'node:fs';
import test from 'node:test';
import assert from 'node:assert/strict';

// Host-side policy oracle only; verified is a synthetic test input, not attestation.
function admit(c, backend, requested, verified, budget) {
 if (!Object.hasOwn(c.backend_defaults,backend)) return {ok:false,reason:"unknown-backend"};
 const profile=requested===null?c.backend_defaults[backend]:requested;
 if (typeof profile!=="string"||!Object.hasOwn(c.profiles,profile)) return {ok:false,reason:"unknown-profile"};
 if (!Number.isSafeInteger(budget)||budget<1) return {ok:false,reason:"invalid-budget"};
 if (!Array.isArray(verified)||!verified.includes(profile)) return {ok:false,reason:"unverified-profile"};
 return {ok:true,profile,budget};
}
function check(c) {
 const backends=["forge","cranelift","llvm"], profiles=["adaptive","rapid","precision","realtime"];
 const expectDefaults=["adaptive","rapid","precision"];
 let cases=0;
 for(let b=0;b<backends.length;b++) for(const requested of [null,...profiles,"unknown"]) for(let mask=0;mask<16;mask++) for(const budget of [0,1,64,Number.MAX_SAFE_INTEGER,Number.MAX_SAFE_INTEGER+1,-1,1.5]) {
 const verified=profiles.filter((_,i)=>(mask&(1<<i))!==0);
 const chosen=requested===null?expectDefaults[b]:requested;
 const allowed=profiles.includes(chosen)&&verified.includes(chosen)&&[1,64,Number.MAX_SAFE_INTEGER].includes(budget);
 const r=admit(c,backends[b],requested,verified,budget);
 if(r.ok!==allowed||(r.ok&&(r.profile!==chosen||r.budget!==budget)))throw Error("admission mismatch");
 cases++;
 }
 for(const bad of ["constructor","__proto__","unknown"]) {if(admit(c,bad,null,profiles,1).ok)throw Error("unknown backend admitted");cases++;}
 return cases;
}
const c=JSON.parse(readFileSync(new URL('../contracts/native-policy-v1.json',import.meta.url),'utf8'));
test('native profile admission preserves explicit constraints and fails closed',()=>assert.equal(check(c),2019));

// A synthetic capability record is scoped to a backend, profile and maximum
 // admitted budget. This reference model does not authenticate such records.
function admitBound(c, backend, requested, receipts, budget) {
 if (typeof backend !== "string" || !Object.hasOwn(c.backend_defaults, backend)) return null;
 if (!Number.isSafeInteger(budget) || budget <= 0 || !Array.isArray(receipts)) return null;
 const profile = requested === null ? c.backend_defaults[backend] : requested;
 if (typeof profile !== "string" || !Object.hasOwn(c.profiles, profile)) return null;
 const seen = new Set();
 let limit = null;
 for (const r of receipts) {
  if (!r || Object.getPrototypeOf(r) !== Object.prototype ||
      Reflect.ownKeys(r).length !== 3 ||
      !["backend","profile","limit"].every(k => Object.hasOwn(r,k)) ||
      typeof r.backend !== "string" || !Object.hasOwn(c.backend_defaults,r.backend) ||
      typeof r.profile !== "string" || !Object.hasOwn(c.profiles,r.profile) ||
      !Number.isSafeInteger(r.limit) || r.limit <= 0) return null;
  const key = r.backend + ":" + r.profile;
  if (seen.has(key)) return null;
  seen.add(key);
  if (r.backend === backend && r.profile === profile) limit = r.limit;
 }
 return limit !== null && budget <= limit ? {backend,profile,budget} : null;
}
test("capability records bind backend, profile and ceiling without fallback", () => {
 const bs = ["forge","cranelift","llvm"], ps = ["adaptive","rapid","precision","realtime"];
 let cases = 0;
 for (const backend of bs) for (const requested of [null,...ps]) {
  const chosen = requested === null ? c.backend_defaults[backend] : requested;
  for (const rb of bs) for (const rp of ps) for (const limit of [1,8,Number.MAX_SAFE_INTEGER])
   for (const budget of [0,1,2,8,9,Number.MAX_SAFE_INTEGER,Number.MAX_SAFE_INTEGER+1]) {
    const got = admitBound(c,backend,requested,[{backend:rb,profile:rp,limit}],budget);
    const ok = rb === backend && rp === chosen && budget >= 1 && budget <= limit;
    assert.deepEqual(got,ok ? {backend,profile:chosen,budget} : null);
    cases++;
   }
 }
 assert.equal(cases,3780);
 const r = {backend:"forge",profile:"adaptive",limit:8};
 for (const receipts of [[r,r],[r,{...r,limit:9}],[r,{...r,extra:true}],[r,null],[{...r,limit:NaN}],[]])
  assert.equal(admitBound(c,"forge",null,receipts,1),null);
 assert.equal(admitBound(c,["forge"],null,[r],1),null);
 assert.equal(admitBound(c,"forge","realtime",[r],1),null);
 assert.equal(admitBound(c,"forge",null,[r],9),null);
});
