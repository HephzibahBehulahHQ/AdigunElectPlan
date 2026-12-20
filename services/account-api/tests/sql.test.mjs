import {deflateRawSync,inflateRawSync} from 'node:zlib';
import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {PGlite} from '@electric-sql/pglite';
import {pgcrypto} from '@electric-sql/pglite/contrib/pgcrypto';

test('isolated PostgreSQL preserves product membership, fresh OTP sessions and owner-only recovery',async()=>{
 const db=new PGlite({extensions:{pgcrypto}}),a='aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa',b='bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb',sidA='aaaaaaaa-1111-4111-8111-aaaaaaaaaaaa',sidB='bbbbbbbb-1111-4111-8111-bbbbbbbbbbbb',proof='f'.repeat(72),password='a'.repeat(64),nextPassword='c'.repeat(64);
 const query=async(sql,params=[]) => (await db.query(sql,params)).rows;
 const rpc=async(name,email='a@example.invalid',pass=password,key=proof)=>(await query(`select public.adigunelectplan_${name}($1,$2,$3) as ok`,[key,email,pass]))[0].ok;
 const claims=async(id,email,sid,otp=true)=>{await db.exec('reset role');await query("select set_config('request.jwt.claims',$1,false)",[JSON.stringify({sub:id,email,role:'authenticated',session_id:sid,exp:Math.floor(Date.now()/1000)+3600,is_anonymous:false,amr:otp?[{method:'otp',timestamp:Math.floor(Date.now()/1000)}]:[]})]);await db.exec('set role authenticated')};
 try{
 await db.exec(`create role anon;create role authenticated;create schema auth;create schema extensions;create extension pgcrypto with schema extensions;create table auth.users(id uuid primary key,email_confirmed_at timestamptz,is_anonymous boolean default false);create table auth.sessions(id uuid primary key,user_id uuid not null references auth.users(id),not_after timestamptz);insert into auth.users values('${a}',now()),('${b}',now());insert into auth.sessions(id,user_id) values('${sidA}','${a}'),('${sidB}','${b}');create function auth.uid() returns uuid language sql stable as $$select nullif(current_setting('request.jwt.claims',true)::jsonb->>'sub','')::uuid$$;create function auth.jwt() returns jsonb language sql stable as $$select current_setting('request.jwt.claims',true)::jsonb$$;grant usage on schema auth to anon,authenticated;`);
 await db.exec(readFileSync(new URL('../../../supabase/migrations/20261220124156_adigunelectplan_product_accounts.sql',import.meta.url),'utf8'));
 await db.exec(readFileSync(new URL('../../../supabase/migrations/20261220124210_adigunelectplan_ticket_identity.sql',import.meta.url),'utf8'));
 await db.exec(readFileSync(new URL('../../../supabase/migrations/20261220161500_electplan_private_workspace.sql',import.meta.url),'utf8'));
 await query('insert into adigunelectplan_private.account_worker_key(proof_hash) values(sha256(convert_to($1,\'UTF8\'))) ',[proof]);
 await claims(a,'a@example.invalid',sidA,false);assert.equal(await rpc('activate_product_account'),false,'no activation without a fresh email OTP');
 await claims(a,'a@example.invalid',sidA);assert.equal(await rpc('activate_product_account','a@example.invalid',password,'x'.repeat(72)),false,'wrong worker proof denied');assert.equal(await rpc('activate_product_account'),true);assert.equal(await rpc('activate_product_account'),false,'duplicate activation does not replace password');
 assert.equal((await query('select public.adigunelectplan_has_verified_product_session() as ok'))[0].ok,false,'registration does not release a verified product session');
 assert.equal(await rpc('verify_product_session','a@example.invalid','b'.repeat(64)),false);assert.equal(await rpc('verify_product_session'),true);assert.equal((await query('select public.adigunelectplan_has_verified_product_session() as ok'))[0].ok,true);
 const ticket='cccccccc-cccc-4ccc-8ccc-cccccccccccc';
 let issueCount=0;
 const issue=async()=> (await query("select public.adigunelectplan_account_ticket($1,'issue',$2,$3) as ok",[proof,issueCount++===0?ticket:'dddddddd-dddd-4ddd-8ddd-'+String(issueCount).padStart(12,'0'),Date.now()+60000]))[0].ok;
 const verified=async()=> (await query('select public.adigunelectplan_has_verified_product_session() as ok'))[0].ok;
 const owner=async()=> {await db.exec('reset role;set role anon');try{return (await query('select public.adigunelectplan_account_ticket_owner($1,$2) as id',[proof,ticket]))[0].id;}finally{await db.exec('reset role;set role authenticated')}};
 assert.equal(await issue(),true);assert.equal(await owner(),a);
 const workspace=async(id,payload,key=proof)=>{
   await db.exec('reset role;set role anon');
   try{return (await query('select public.adigunelectplan_workspace($1,$2,$3) as result',[key,id,payload]))[0].result;}
   finally{await db.exec('reset role;set role authenticated');}
 };
 await db.exec('reset role');
 await db.exec(readFileSync(new URL('../../../supabase/migrations/20261220220000_electplan_profile_picture.sql',import.meta.url),'utf8'));
 await db.exec('set role authenticated');
 const picture=async(id,payload)=>{
   await db.exec('reset role;set role anon');
   try{return (await query('select public.adigunelectplan_picture($1,$2,$3) as result',[proof,id,payload]))[0].result;}
   finally{await db.exec('reset role;set role authenticated');}
 };
 const pixels='092c44'.repeat(4096);
 assert.equal((await picture(ticket,{action:'set-picture',pixels:'invalid'})).error,'invalid-request');
 assert.deepEqual(await picture(ticket,{action:'set-picture',pixels}),{pixels});
 const original=readFileSync(new URL('../../../crates/openecraft-core/src/archive/fixtures/format7.oec',import.meta.url));
 const pack=bytes=>'oec-deflate-base64:'+deflateRawSync(bytes).toString('base64');
 const packed=pack(original);
 const create={action:'create',name:'Cabinet A',packed};
 assert.equal((await workspace(ticket,create,'x'.repeat(72))).error,'sign-in-required');
 assert.equal((await workspace(ticket,{...create,owner_id:b})).error,'invalid-request');
 assert.equal((await workspace(ticket,{...create,packed:'wrong format'})).error,'invalid-request');
 const project=await workspace(ticket,create);
 assert.equal(project.revision,1);
 const id=project.id;
 assert.equal((await workspace(ticket,{action:'set-profile',name:'Owner A',revision:0})).revision,1);
 assert.equal((await workspace(ticket,{action:'set-profile',name:'late',revision:0})).error,'revision-conflict');
 const open={action:'open',id};
 const file=await workspace(ticket,open);
 assert.deepEqual(inflateRawSync(Buffer.from(file.packed.split(':')[1],'base64')),original);
 assert.equal((await workspace(ticket,{action:'rename',name:'Cabinet revision',id,revision:1})).revision,2);
 assert.equal((await workspace(ticket,{action:'save',packed,id,revision:1})).error,'revision-conflict');
 assert.equal((await workspace(ticket,{action:'save',packed,id,revision:2})).revision,3);
 const listing=await workspace(ticket,{action:'list'});
 assert.equal(listing.projects[0].name,'Cabinet revision');
 assert.equal(listing.projects[0].packed,undefined);
 await db.exec('reset role');await query('update auth.users set is_anonymous=true where id=$1',[a]);
 assert.equal((await workspace(ticket,open)).error,'sign-in-required');
 await db.exec('reset role');await query('update auth.users set is_anonymous=false where id=$1',[a]);

 await db.exec('reset role');await query('update auth.sessions set not_after=now()-interval \'1 second\' where id=$1',[sidA]);await claims(a,'a@example.invalid',sidA);
 assert.equal((await workspace(ticket,open)).error,'sign-in-required');
 assert.equal(await verified(),false,'expired provider session invalidates membership');assert.equal(await owner(),null,'expired provider session hides ticket identity');assert.equal(await issue(),false);
 await db.exec('reset role');await query('update auth.sessions set not_after=null where id=$1',[sidA]);await query('update auth.sessions set user_id=$1 where id=$2',[b,sidA]);await claims(a,'a@example.invalid',sidA);assert.equal(await verified(),false,'provider session owner must match');assert.equal(await issue(),false);
 await db.exec('reset role');await query('update auth.sessions set user_id=$1 where id=$2',[a,sidA]);await query('update auth.users set email_confirmed_at=null where id=$1',[a]);await claims(a,'a@example.invalid',sidA);assert.equal(await verified(),false,'unconfirmed provider user denied');assert.equal(await owner(),null);assert.equal(await issue(),false);
 await db.exec('reset role');await query('update auth.users set email_confirmed_at=now() where id=$1',[a]);await claims(a,'a@example.invalid',sidA);
 for(const exp of [Math.floor(Date.now()/1000)-1,null,'malformed']){await db.exec('reset role');await query("select set_config('request.jwt.claims',($1::jsonb)::text,false)",[JSON.stringify({sub:a,session_id:sidA,is_anonymous:false,exp})]);await db.exec('set role authenticated');assert.equal(await verified(),false,'missing, malformed or expired JWT denied');assert.equal(await issue(),false);}
 await claims(a,'a@example.invalid',sidA);assert.equal(await verified(),true);
 await claims(b,'b@example.invalid',sidB);assert.equal(await rpc('verify_product_session','a@example.invalid'),false,'B cannot sign in as A');assert.equal(await rpc('activate_product_account','b@example.invalid'),true);assert.equal(await rpc('verify_product_session','b@example.invalid'),true);
 const ticketB='eeeeeeee-eeee-4eee-8eee-eeeeeeeeeeee';
 assert.equal((await query("select public.adigunelectplan_account_ticket($1,'issue',$2,$3) as ok",[proof,ticketB,Date.now()+60000]))[0].ok,true);
 assert.deepEqual(await workspace(ticketB,{action:'list'}),{projects:[]});
 assert.deepEqual(await picture(ticketB,{action:'picture'}),{pixels:null});
 assert.deepEqual(await picture(ticket,{action:'picture'}),{pixels});
 assert.deepEqual(await picture(ticket,{action:'remove-picture'}),{pixels:null});
 assert.deepEqual(await workspace(ticketB,{action:'profile'}),{name:'',revision:0});
 for(const action of ['open','save','rename','delete']){
   assert.equal((await workspace(ticketB,{action,id,revision:3,name:'B',packed})).error,'not-found');
 }
 assert.equal((await workspace(ticket,open)).revision,3);
 assert.equal((await workspace(ticket,{action:'profile'})).name,'Owner A');
 const copy=await workspace(ticketB,create);
 assert.notEqual(copy.id,id);
 assert.equal((await workspace(ticketB,{action:'delete',id:copy.id,revision:1})).deleted,copy.id);
 assert.deepEqual(await workspace(ticketB,{action:'list'}),{projects:[]});
 for(const role of ['anon','authenticated']){
   await db.exec('reset role;set role '+role);
   for(const table of ['display_profiles','project_files','profile_pictures'])await assert.rejects(query('select * from adigunelectplan_private.'+table),{code:'42501'});
 }
 await assert.rejects(query('select public.adigunelectplan_workspace($1,$2,$3)',[proof,ticket,{action:'list'}]),{code:'42501'});

 await claims(a,'a@example.invalid',sidA);assert.equal(await rpc('reset_product_password','a@example.invalid',nextPassword),true);assert.equal((await query('select public.adigunelectplan_has_verified_product_session() as ok'))[0].ok,false,'password recovery revokes own product sessions');assert.equal(await rpc('verify_product_session'),false,'old product password denied');assert.equal(await rpc('verify_product_session','a@example.invalid',nextPassword),true);
 assert.equal((await workspace(ticket,open)).error,'sign-in-required');
 assert.deepEqual(await workspace(ticketB,{action:'list'}),{projects:[]});
 await claims(b,'b@example.invalid',sidB);assert.equal((await query('select public.adigunelectplan_has_verified_product_session() as ok'))[0].ok,true,'A recovery does not revoke B');
 try{await query('select * from adigunelectplan_private.product_accounts');assert.fail('password records must not be selectable')}catch(error){assert.equal(error.code,'42501')}
 await db.exec('reset role;set role anon');try{await query('select * from adigunelectplan_private.verified_sessions');assert.fail('anon must not read session records')}catch(error){assert.equal(error.code,'42501')}
 }finally{await db.close()}
});
