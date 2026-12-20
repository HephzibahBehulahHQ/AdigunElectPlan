import {test, mock} from 'node:test';
import assert from 'node:assert/strict';
import core from '../../../supabase/functions/adigunelectplan-accounts/account-core.mjs';
import {createEdgeAccountHandler, PRODUCT_ORIGIN} from '../../../supabase/functions/adigunelectplan-accounts/edge-transport.mjs';
import {createElectPlanAccount} from '../../../supabase/client/electplan-account.mjs';
const endpoint='https://fqcbfnktdvqojyezxeis.supabase.co/functions/v1/adigunelectplan-accounts';
const installationId='ffb7a09c-afbe-4c09-9bad-40dc2159e8ee';
function fixture() {
  const leases=new Map(),sessions=new Map();let now=Date.now(),claims=0,reads=0;
  const env={SUPABASE_URL:'https://fqcbfnktdvqojyezxeis.supabase.co',SUPABASE_PUBLISHABLE_KEY:'test-public',ACCOUNT_SECRET:'test-only-encryption-key',ACCOUNT_RPC_PROOF:'test-only-proof',ACCOUNT_LIMITER:{limit:async()=>({success:true})},GUEST_TRIALS:{
    async claim(key){claims++;if(!leases.has(key))leases.set(key,{startedAt:now,expiresAt:now+240000});return {...leases.get(key),serverNow:now};},
    async read(key){reads++;return leases.has(key)?{...leases.get(key),serverNow:now}:null;}},
    PRODUCT_SESSIONS:{
      async issue(id,expiresAt){if(sessions.has(id))return false;sessions.set(id,expiresAt);return true;},
      async active(id){return (sessions.get(id)??0)>Date.now();},
      async revoke(id){sessions.delete(id);return true;}
    }};
  const handler=createEdgeAccountHandler({core,env});
  const post=async(body,origin=PRODUCT_ORIGIN)=>{
    const response=await handler(new Request(endpoint,{method:'POST',headers:{Origin:origin,'Content-Type':'application/json'},body:JSON.stringify(body)}));
    return {response,data:await response.json()};
  };
  return {env,handler,post,leases,advance:ms=>{now+=ms;},stats:()=>({claims,reads})};
}
test('public landing/status/preflight never starts a guest trial',async()=>{
  const f=fixture();let r=await f.post({step:'guest'});assert.equal(r.data.trialAvailable,true);assert.equal(r.data.remainingMs,0);assert.deepEqual(f.stats(),{claims:0,reads:0});
  const preflight=await f.handler(new Request(endpoint,{method:'OPTIONS',headers:{Origin:PRODUCT_ORIGIN,'Access-Control-Request-Method':'POST','Access-Control-Request-Headers':'content-type'}}));assert.equal(preflight.status,204);assert.equal(preflight.headers.get('Access-Control-Allow-Origin'),PRODUCT_ORIGIN);assert.equal(preflight.headers.has('Access-Control-Allow-Credentials'),false);
  assert.equal((await f.handler(new Request(endpoint,{headers:{Origin:PRODUCT_ORIGIN}}))).status,405);assert.deepEqual(f.stats(),{claims:0,reads:0});
});
test('real encrypted trial is exactly240000ms and tabs, reload and expiry never remint the lease',async()=>{
  const f=fixture();const first=await f.post({step:'guest',allowStart:true,installationId});
  assert.equal(first.response.status,200);assert.equal(first.data.expiresAt-first.data.startedAt,240000);assert.equal(first.data.remainingMs,240000);assert.match(first.data.leaseId,/^[a-f0-9]{64}$/);
  assert.match(first.data.ticketUpdates.trial,/^[0-9a-f]{24}\./);assert.equal(first.response.headers.has('Set-Cookie'),false);
  assert.equal(first.response.headers.get('Cache-Control'),'no-store');
  const tickets={trial:first.data.ticketUpdates.trial};f.advance(1);
  const replay=await f.post({step:'guest',allowStart:true,installationId,tickets});assert.equal(replay.data.remainingMs,239999);assert.equal(replay.data.expiresAt,first.data.expiresAt);assert.equal(replay.data.leaseId,first.data.leaseId);
  const otherTab=await f.post({step:'guest',allowStart:true,installationId});assert.equal(otherTab.data.expiresAt,first.data.expiresAt);assert.equal(f.leases.size,1);
  f.advance(239999);
  for(const payload of [{step:'guest',tickets},{step:'guest',tickets,allowStart:true,installationId:'f02f2343-50ab-4492-a83b-88cc832a5244'},{step:'guest',allowStart:true,installationId}]){
    const expired=await f.post(payload);assert.equal(expired.data.remainingMs,0);assert.equal(expired.data.trialAvailable,false);assert.equal(expired.data.expiresAt,first.data.expiresAt);
  }
  assert.equal(f.leases.size,1);
});
test('strict origin, route, envelope and request-size checks do not invoke the account core',async()=>{
  const f=fixture();const calls=[];const handler=createEdgeAccountHandler({core:{fetch:async()=>{calls.push(1);throw Error('must not run');}},env:f.env});
  for(const origin of ['https://another-product.example', 'null','']) assert.equal((await handler(new Request(endpoint,{method:'POST',headers:{Origin:origin,'Content-Type':'application/json'},body:'{}'}))).status,403);
  const request=(body,path=endpoint)=>new Request(path,{method:'POST',headers:{Origin:PRODUCT_ORIGIN,'Content-Type':'application/json'},body});
  for(const body of ['[]','null','{"step":"guest","provider":"evil"}',JSON.stringify({step:'guest',leaseId:'not-an-access-credential'}),JSON.stringify({step:'guest',tickets:{session:'fake'}}),JSON.stringify({step:'guest',tickets:{another:'fake'}}),JSON.stringify({step:'guest',password:'x'.repeat(17000)})])assert.equal((await handler(request(body))).status,400);
  assert.equal((await handler(request('{}',endpoint+'?token=forbidden'))).status,404);assert.equal(calls.length,0);
});
test('missing store, invalid DB deadlines and unavailable throttle fail closed without local trial fallback',async()=>{
  const f=fixture();delete f.env.GUEST_TRIALS;assert.equal((await f.post({step:'guest',allowStart:true,installationId})).response.status,503);
  const g=fixture();g.env.GUEST_TRIALS.claim=async()=>({startedAt:1000,expiresAt:240999,serverNow:1000});assert.equal((await g.post({step:'guest',allowStart:true,installationId})).response.status,503);
  const h=fixture();h.env.ACCOUNT_LIMITER.limit=async()=>({success:false});assert.equal((await h.post({step:'guest',allowStart:true,installationId})).response.status,429);assert.equal(h.leases.size,0);
});
test('syntactically valid forged encrypted ticket cannot create a fresh trial',async()=>{
  const f=fixture();const bad='00'.repeat(12)+'.'+'00'.repeat(32);const r=await f.post({step:'guest',allowStart:true,installationId,tickets:{trial:bad}});assert.equal(r.data.remainingMs,0);assert.equal(r.data.trialAvailable,false);assert.equal(f.leases.size,0);
});
test('sign-out revokes the verified product session, rejects replay and preserves the guest lease',async()=>{
  const f=fixture();const first=await f.post({step:'guest',allowStart:true,installationId});f.advance(240000);let sends=0,checks=0;
  const stub=mock.method(globalThis,'fetch',async(url,init)=>{
    const payload=JSON.parse(init.body);
    if(url.pathname==='/auth/v1/otp'){sends++;return Response.json({});}
    if(url.pathname==='/auth/v1/verify')return Response.json({access_token:'synthetic-provider-access',expires_in:3600,refresh_token:'synthetic-refresh',user:{id:'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa',email:'synthetic@example.test',email_confirmed_at:'2026-01-01'}});
    assert.equal(url.hostname,'fqcbfnktdvqojyezxeis.supabase.co');assert.ok(url.pathname.startsWith('/rest/v1/rpc/adigunelectplan_'));assert.equal(payload.worker_proof,'test-only-proof');checks++;return Response.json(true);
  });
  try{
    const saved = new Map();
    const storage = {
      getItem: key => saved.get(key),
      setItem: (key, value) => saved.set(key, value),
      removeItem: key => saved.delete(key),
    };
    const fetcher = (url, options) => {
      assert.equal(url, endpoint);
      assert.equal(options.credentials, 'omit');
      return f.handler(new Request(url, {...options, headers: {...options.headers, Origin: PRODUCT_ORIGIN}}));
    };
    const client = createElectPlanAccount({fetcher, storage});
    assert.deepEqual(await client.status(), {step: 'guest'});
    assert.deepEqual(await client.begin('sign-in', 'synthetic@example.test', 'Only synthetic product password'), {step: 'verify'});
    assert.equal(saved.size, 0);
    const verified = await client.verify('123456');
    assert.equal(verified.step, 'signed-in');
    assert.ok(verified.expiresAt - Date.now() > 240000);
    assert.equal(saved.size, 1);
    const [session] = saved.values();
    const reopened = createElectPlanAccount({fetcher, storage});
    assert.deepEqual(await reopened.status(), verified);
    const tickets = {session, trial: first.data.ticketUpdates.trial};
    const revoke=f.env.PRODUCT_SESSIONS.revoke;
    f.env.PRODUCT_SESSIONS.revoke=async()=>false;
    await assert.rejects(reopened.signOut(), /account-unavailable/);
    assert.deepEqual([...saved.values()], [session]);
    f.env.PRODUCT_SESSIONS.revoke=revoke;
    assert.deepEqual(await reopened.signOut(), {step: 'signed-out'});
    assert.equal(saved.size, 0);
    assert.equal(sends,1);assert.equal(checks,2);
    const replay=await f.post({step:'guest',tickets});
    assert.equal(replay.data.step,'guest');assert.equal(replay.data.expiresAt,first.data.expiresAt);
    assert.equal(replay.data.remainingMs,0);
    assert.deepEqual((await f.post({step:'sign-out',tickets})).data.ticketUpdates,{session:null});
    // No requests left this process; all provider responses above are explicit fixtures.
  }finally{stub.mock.restore();}
});
test('exact fqcb host, ElectPlan Origin and preflight header scope reject cross-product callers',async()=>{
 const f=fixture();
 for(const origin of [PRODUCT_ORIGIN+'/',PRODUCT_ORIGIN+'.attacker.test','https://adigungamesbank.hephzibahbehulah.com','https://adigunelectplan.hephzibahbehulah.com:4430']){
  const r=await f.post({step:'guest'},origin);assert.equal(r.response.status,403);assert.equal(r.response.headers.has('Access-Control-Allow-Origin'),false);
 }
 for(const host of ['https://vnckoocsookbaqalybje.supabase.co','https://attacker.test']){
  const r=await f.handler(new Request(host+'/functions/v1/adigunelectplan-accounts',{method:'POST',headers:{Origin:PRODUCT_ORIGIN,'Content-Type':'application/json'},body:'{}'}));assert.equal(r.status,404);
 }
 for(const headers of ['authorization','content-type, x-another','cookie']){
  const r=await f.handler(new Request(endpoint,{method:'OPTIONS',headers:{Origin:PRODUCT_ORIGIN,'Access-Control-Request-Method':'POST','Access-Control-Request-Headers':headers}}));assert.equal(r.status,403);
 }
 assert.deepEqual(f.stats(),{claims:0,reads:0});
});
test('concurrent first entry shares DB key/deadline; tampering and a different product secret cannot renew it',async()=>{
 const f=fixture();const results=await Promise.all(Array.from({length:6},()=>f.post({step:'guest',allowStart:true,installationId})));
 assert.equal(f.leases.size,1);assert.equal(new Set(results.map(r=>r.data.expiresAt)).size,1);assert.equal(new Set(results.map(r=>r.data.leaseId)).size,1);
 const ticket=results[0].data.ticketUpdates.trial;const changed=ticket.slice(0,-1)+(ticket.endsWith('0')?'1':'0');
 const bad=await f.post({step:'guest',allowStart:true,installationId,tickets:{trial:changed}});assert.equal(bad.data.remainingMs,0);assert.equal(bad.data.trialAvailable,false);
 f.env.ACCOUNT_SECRET='a different independently scoped product secret';
 const cross=await f.post({step:'guest',allowStart:true,installationId,tickets:{trial:ticket}});assert.equal(cross.data.remainingMs,0);assert.equal(cross.data.trialAvailable,false);assert.equal(f.leases.size,1);
});
test('DB deadline mismatch/missing rows and invalid provider configuration fail closed',async()=>{
 const f=fixture();const first=await f.post({step:'guest',allowStart:true,installationId});
 f.env.GUEST_TRIALS.read=async()=>({startedAt:first.data.startedAt+1,expiresAt:first.data.expiresAt+1,serverNow:first.data.serverNow+1});
 assert.equal((await f.post({step:'guest',tickets:{trial:first.data.ticketUpdates.trial}})).response.status,503);
 f.env.GUEST_TRIALS.read=async()=>null;assert.equal((await f.post({step:'guest',tickets:{trial:first.data.ticketUpdates.trial}})).response.status,503);
 f.env.SUPABASE_URL='https://vnckoocsookbaqalybje.supabase.co';assert.equal((await f.post({step:'guest',allowStart:true,installationId})).response.status,503);
});
test('expired challenge and invalid provider identity never issue a member ticket',async()=>{
 const f=fixture();const now=Date.now();const clock=mock.method(Date,'now',()=>now);let verifyCalls=0;
 const stub=mock.method(globalThis,'fetch',async(url)=>{
  if(url.pathname==='/auth/v1/otp')return Response.json({});
  if(url.pathname==='/auth/v1/verify'){verifyCalls++;return Response.json({access_token:'synthetic',refresh_token:'synthetic',user:{email:'other@example.test',email_confirmed_at:'2026-01-01',is_anonymous:true}})}
  return Response.json(true);
 });
 try{
  const begin=await f.post({step:'begin',mode:'register',email:'synthetic@example.test',password:'Only synthetic product password'});
  const tickets={challenge:begin.data.ticketUpdates.challenge};
  const wrong=await f.post({step:'verify',code:'123456',tickets});assert.equal(wrong.response.status,503);assert.equal(wrong.data.ticketUpdates.session,undefined);assert.equal(verifyCalls,1);
  clock.mock.mockImplementation(()=>now+600001);
  const expired=await f.post({step:'verify',code:'123456',tickets});assert.equal(expired.response.status,400);assert.equal(verifyCalls,1);assert.equal(expired.data.ticketUpdates.session,undefined);
 }finally{stub.mock.restore();clock.mock.restore()}
});
test('lookalike media types and unknown ticket fields are rejected, and browser cookies are never credentials',async()=>{
 const f=fixture();
 const bad=await f.handler(new Request(endpoint,{method:'POST',headers:{Origin:PRODUCT_ORIGIN,'Content-Type':'application/jsonp'},body:'{}'}));assert.equal(bad.status,415);
 const unknown=await f.post({step:'guest',tickets:{auth:'00'.repeat(12)+'.'+'00'.repeat(32)}});assert.equal(unknown.response.status,400);
 const first=await f.post({step:'guest',allowStart:true,installationId});
 const response=await f.handler(new Request(endpoint,{method:'POST',headers:{Origin:PRODUCT_ORIGIN,'Content-Type':'application/json','Cookie':'__Host-adigunelectplan-trial='+first.data.ticketUpdates.trial},body:JSON.stringify({step:'guest'})}));
 const body=await response.json();assert.equal(body.remainingMs,0);assert.equal(body.trialAvailable,true);assert.equal(response.headers.has('Set-Cookie'),false);assert.equal(response.headers.has('Access-Control-Allow-Credentials'),false);
});

test('registration confirms creation without signing in; legacy tickets resolve only an active verified owner',async()=>{
 const f=fixture(),A='aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa',ticket='22222222-2222-4222-8222-222222222222';let issued=0;
 f.env.PRODUCT_SESSIONS.issue=async()=>{issued++;return true};
 const stub=mock.method(globalThis,'fetch',async(url)=>url.pathname==='/auth/v1/verify'?Response.json({access_token:'synthetic-provider-access',expires_in:3600,refresh_token:'synthetic-refresh',user:{id:A,email:'synthetic@example.test',email_confirmed_at:'2026-01-01'}}):Response.json(url.pathname.startsWith('/rest/')?true:{}));
 try{
  const begun=await f.post({step:'begin',mode:'register',email:'synthetic@example.test',password:'Only synthetic product password'}),created=await f.post({step:'verify',code:'123456',tickets:{challenge:begun.data.ticketUpdates.challenge}});assert.equal(created.data.step,'registered');assert.equal(created.data.ticketUpdates.session,undefined);assert.equal(issued,0);
  const e=new TextEncoder(),raw=await crypto.subtle.digest('SHA-256',e.encode('adigunelectplan:challenge:'+f.env.ACCOUNT_SECRET)),key=await crypto.subtle.importKey('raw',raw,'AES-GCM',false,['encrypt']),iv=crypto.getRandomValues(new Uint8Array(12)),sealed=await crypto.subtle.encrypt({name:'AES-GCM',iv},key,e.encode(JSON.stringify({kind:'session',id:ticket,expiresAt:Date.now()+60000}))),hex=b=>Buffer.from(b).toString('hex'),legacy=hex(iv)+'.'+hex(sealed);
  f.env.PRODUCT_SESSIONS.active=async id=>id===ticket;f.env.PRODUCT_SESSIONS.owner=async id=>id===ticket?A:null;
  const restored=await f.post({step:'guest',tickets:{session:legacy}});assert.equal(restored.data.step,'signed-in');assert.equal(restored.data.userId,A);assert.equal(restored.data.privateIdentityReady,true);
  f.env.PRODUCT_SESSIONS.owner=async()=>null;const revoked=await f.post({step:'guest',tickets:{session:legacy}});assert.equal(revoked.data.step,'guest');assert.equal(revoked.data.userId,undefined);
  f.env.PRODUCT_SESSIONS.owner=async()=>{throw Error('synthetic unavailable')};const outage=await f.post({step:'guest',tickets:{session:legacy}});assert.equal(outage.response.status,503);assert.equal(outage.data.ticketUpdates.session,undefined);
 }finally{stub.mock.restore()}
});

test('client preserves only validated verified identity on restore and trial, and registration remains separate', async () => {
  const A='aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa';
  const ticket='a'.repeat(24)+'.'+'b'.repeat(34);
  const storage={getItem:()=>ticket,setItem(){},removeItem(){}};
  let result={step:'signed-in',expiresAt:Date.now()+60000,privateIdentityReady:true,userId:A};
  const client=createElectPlanAccount({storage,fetcher:async()=>Response.json(result)});
  assert.deepEqual(await client.status(),result);
  assert.deepEqual(await client.startTrial(installationId),{...result,remainingMs:undefined});
  result={...result,userId:'not-a-stable-uuid'};
  assert.deepEqual(await client.status(),{step:'signed-in',expiresAt:result.expiresAt,privateIdentityReady:false});
  result={step:'verify',ticketUpdates:{challenge:ticket}};
  assert.deepEqual(await client.begin('register','synthetic@example.test','synthetic-password'),{step:'verify'});
  result={step:'registered',ticketUpdates:{challenge:null}};
  assert.deepEqual(await client.verify('123456'),{step:'registered'});
});

test('sign-in binds the issued ticket and response to the earliest provider deadline',async()=>{
  const f=fixture(), issued=[];
  const now=Math.floor(Date.now()/1000);
  let expiry;
  f.env.PRODUCT_SESSIONS.issue=async(_,deadline)=>{issued.push(deadline);return true;};
  const stub=mock.method(globalThis,'fetch',async url=>url.pathname==='/auth/v1/verify'
    ?Response.json({...expiry,access_token:'fixture',refresh_token:'fixture',
      user:{id:'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa',email:'synthetic@example.test',email_confirmed_at:'2026-01-01'}})
    :Response.json(url.pathname.startsWith('/rest/')?true:{}));
  try {
    for (expiry of [{},{expires_at:now-5},{expires_in:0},{expires_in:'90'},{expires_in:3600,expires_at:now+120},{expires_in:60}]) {
      const first=await f.post({step:'begin',mode:'sign-in',email:'synthetic@example.test',password:'Synthetic fixture pass'});
      const {response,data}=await f.post({step:'verify',code:'123456',tickets:first.data.ticketUpdates});
      if (expiry.expires_at===now+120 || expiry.expires_in===60) {
        assert.equal(response.status,200);
        assert.equal(data.expiresAt,issued.at(-1));
        assert.equal(data.remainingMs,data.expiresAt-data.serverNow);
        if (expiry.expires_at) assert.equal(data.expiresAt,(now+120)*1000);
        else assert.ok(data.remainingMs>0 && data.remainingMs<=60000);
      } else {
        assert.equal(response.status,503);
        assert.equal(data.ticketUpdates.session,undefined);
        assert.equal(data.ticketUpdates.challenge,null);
      }
    }
    assert.equal(issued.length,2);
  } finally {stub.mock.restore();}
});

test('OTP send and verification retain bounded provider delays and never guess a wait',async()=>{
  const f=fixture();
  const begin={step:'begin',mode:'register',email:'synthetic@example.test',password:'Synthetic fixture pass'};
  let hint;
  const stub=mock.method(globalThis,'fetch',async()=>hint===undefined?Response.json({}):
    Response.json({message:'private detail'},{status:429,headers:{'retry-after':hint}}));
  try {
    const challenge=(await f.post(begin)).data.ticketUpdates;
    for (const body of [begin,{step:'verify',code:'123456',tickets:challenge}]) {
      for (hint of ['31','-5','0','90000','unknown','1.5',new Date(Date.now()+61000).toUTCString()]) {
        const {response,data}=await f.post(body);
        assert.equal(response.status,429);
        assert.equal(data.error,'wait-and-retry');
        assert.ok(!JSON.stringify(data).includes('private detail'));
        if (hint==='31') assert.equal(data.retryAfterSeconds,31);
        else if (hint.endsWith('GMT')) assert.ok(data.retryAfterSeconds>0 && data.retryAfterSeconds<=61);
        else assert.equal(data.retryAfterSeconds,undefined);
      }
    }
  } finally {stub.mock.restore();}
});

test('browser surfaces only server-bounded 429 delays', async()=>{
  for (const [status,seconds,expected] of [[429,25,25],[429,'25',undefined],[429,90000,undefined],[503,15,undefined]]) {
    const client=createElectPlanAccount({fetcher:async()=>Response.json({error:'wait-and-retry',retryAfterSeconds:seconds},{status})});
    await assert.rejects(client.begin('register','synthetic@example.test','Synthetic fixture pass'),
      e=>e.message==='wait-and-retry' && e.retryAfterSeconds===expected);
  }
});

test('workspace endpoint uses only current product tickets and preserves normal account limits',async()=>{
  const f=fixture();
  const post=async(body)=>f.handler(new Request(endpoint+'/workspace',{method:'POST',
    headers:{Origin:PRODUCT_ORIGIN,'Content-Type':'application/json'},body:JSON.stringify(body)}));
  const operation={action:'list'};
  assert.equal((await post({operation})).status,503);
  f.env.PRIVATE_WORKSPACE_ENABLED=true;
  let calls=0;
  f.env.workspace=async(id,request)=>{
    calls++;
    assert.deepEqual(request,operation);
    return await f.env.PRODUCT_SESSIONS.active(id)?{projects:[]}:{error:'sign-in-required'};
  };
  assert.equal((await post({operation})).status,401);
  assert.equal((await f.post({step:'workspace'})).response.status,400);
  assert.equal((await f.post({step:'begin',email:'a'.repeat(17000)})).response.status,400);
  assert.equal((await post({operation:{action:'create',packed:'a'.repeat(2200000)}})).status,400);
  const stub=mock.method(globalThis,'fetch',async url=>url.pathname==='/auth/v1/verify'
    ?Response.json({access_token:'fixture',refresh_token:'fixture',expires_in:3600,
      user:{id:'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa',email:'synthetic@example.test',email_confirmed_at:'2026-01-01'}})
    :Response.json(url.pathname.startsWith('/rest/')?true:{}));
  try {
    const first=await f.post({step:'begin',mode:'sign-in',email:'synthetic@example.test',password:'Synthetic fixture pass'});
    const result=await f.post({step:'verify',code:'123456',tickets:first.data.ticketUpdates});
    const tickets={session:result.data.ticketUpdates.session};
    assert.equal((await post({operation:{...operation,owner:'b'},tickets})).status,400);
    assert.equal(calls,0);
    f.env.ACCOUNT_LIMITER.limit=async({key})=>({success:key==='ip:edge-global'});
    const response=await post({operation,tickets});
    assert.equal(response.status,200);
    assert.deepEqual(await response.json(),{step:'workspace',result:{projects:[]},ticketUpdates:{}});
    assert.equal((await f.post({step:'sign-out',tickets})).response.status,200);
    assert.equal((await post({operation,tickets})).status,401);
    assert.equal(calls,2);
  } finally {stub.mock.restore();}
});
