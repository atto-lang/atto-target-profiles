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
