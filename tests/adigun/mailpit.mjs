// Disposable CLI stack only. Never open a connection to a hosted account service.
import {execFileSync} from 'node:child_process';
import {randomBytes, createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {deflateRawSync} from 'node:zlib';
import {setTimeout as delay} from 'node:timers/promises';
import assert from 'node:assert/strict';
import core from '../../supabase/functions/adigunelectplan-accounts/account-core.mjs';
import {createEdgeAccountHandler, PRODUCT_ORIGIN, PROVIDER_ORIGIN} from '../../supabase/functions/adigunelectplan-accounts/edge-transport.mjs';
import {productServerEnvironment} from '../../supabase/functions/adigunelectplan-accounts/provider-adapter.mjs';

const api='http://127.0.0.1:54321', inbox='http://127.0.0.1:54324/api/v1';
const local=JSON.parse(execFileSync('supabase',['status','-o','json'],{encoding:'utf8'}));
assert.equal(local.API_URL,api);
assert.ok(local.ANON_KEY);
const random=()=>randomBytes(36).toString('hex');
const proof=random();
const digest=createHash('sha256').update(proof).digest('hex');
execFileSync('docker',['exec','-i','supabase_db_epmailpit','psql','-U','postgres','-v','ON_ERROR_STOP=1'],{
 input:"insert into adigunelectplan_private.account_worker_key(proof_hash) values(decode('"+digest+"','hex'));"
});
const loopback=globalThis.fetch;
globalThis.fetch=async (input,params)=>{
 const url=new URL(input);
 assert.equal(url.origin,PROVIDER_ORIGIN);
 const dest=new URL(api);
 dest.pathname=url.pathname;
 const res=await loopback(dest,{...params,redirect:'error'});
 if(!res.ok)console.log(url.pathname,res.status);
 return res;
};
const env=productServerEnvironment({providerURL:PROVIDER_ORIGIN,publicKey:local.ANON_KEY,
 accountSecret:random(),workerProof:proof,privateWorkspaceEnabled:true});
const handle=createEdgeAccountHandler({core,env});
const mail=async path=>(await loopback(inbox+path,{redirect:'error'})).json();
const seen=new Set();
async function receive(address){
 for(let attempt=0;attempt<30;attempt++){
  const msg=(await mail('/messages')).messages.find(m=>!seen.has(m.ID)&&m.To.some(r=>r.Address===address));
  if(msg){
   seen.add(msg.ID);
   const html=(await mail('/message/'+msg.ID)).HTML;
   const code=html.match(/ElectPlan test code (\d{6})/);
   assert.ok(code,'Expected Mailpit code template');
   return code[1];
  }
  await delay(400);
 }
 throw Error('Local email did not arrive');
}
function client(email){
 let tickets={};
 async function send(body,status=200,workspace=false){
  const res=await handle(new Request(PROVIDER_ORIGIN+'/functions/v1/adigunelectplan-accounts'+(workspace?'/workspace':''),{
   method:'POST',headers:{Origin:PRODUCT_ORIGIN,'Content-Type':'application/json'},body:JSON.stringify({...body,tickets})}));
  const data=await res.json();
  assert.equal(res.status,status,(body.step||body.operation.action)+' '+res.status+' '+(data.error||''));
  for(const [k,v] of Object.entries(data.ticketUpdates||{})){if(v)tickets[k]=v;else delete tickets[k]}
  return data;
 }
 async function flow(mode,password){
  await delay(1400);
  assert.equal((await send({step:'begin',email,password,mode})).step,'verify');
  const result=await send({step:'verify',code:await receive(email)});
  assert.equal(result.step,{'register':'registered','sign-in':'signed-in','reset-password':'password-reset'}[mode]);
  assert.equal(Boolean(tickets.session),mode==='sign-in');
  console.log('PASS',mode);
 }
 return {flow,send,work:async(operation,status)=>(await send({operation},status,true)).result,
 logout:async()=>{assert.equal((await send({step:'sign-out'})).step,'signed-out');await send({operation:{action:'list'}},401,true);console.log('PASS logout')}};
}
const a=client('first@example.test'),b=client('second@example.test');
const one=random(),two=random(),replacement=random();
const bytes=readFileSync(new URL('../../crates/openecraft-core/src/archive/fixtures/format7.oec',import.meta.url));
const packed='oec-deflate-base64:'+deflateRawSync(bytes).toString('base64');
await a.flow('register',one);
await a.work({action:'list'},401);
await a.flow('sign-in',one);
const saved=await a.work({action:'create',name:'Original',packed});
await a.work({action:'rename',name:'Cabinet',...saved});
await a.work({action:'set-profile',name:'First',revision:0});
await a.work({action:'set-picture',pixels:'abcdef'.repeat(4096)});
await a.logout();
await b.flow('register',two);
await b.flow('sign-in',two);
assert.equal((await b.work({action:'list'})).projects.length,0);
assert.equal((await b.work({action:'profile'})).name,'');
assert.equal((await b.work({action:'picture'})).pixels,null);
await b.work({action:'create',name:'Cabinet',packed});
await b.logout();
await a.flow('reset-password',replacement);
await a.work({action:'list'},401);
await a.flow('sign-in',replacement);
const reopened=await a.work({action:'open',id:saved.id});
assert.equal(reopened.name,'Cabinet');
assert.ok(reopened.packed===packed);
assert.equal((await a.work({action:'profile'})).name,'First');
assert.ok((await a.work({action:'picture'})).pixels==='abcdef'.repeat(4096));
await a.logout();
assert.equal(seen.size,6);
console.log('PASS six Mailpit deliveries, separate accounts, profile, picture, native project and recovery');
