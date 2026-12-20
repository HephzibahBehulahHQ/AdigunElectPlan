import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {PGlite} from '@electric-sql/pglite';
import {pgcrypto} from '@electric-sql/pglite/contrib/pgcrypto';

test('isolated PostgreSQL preserves product membership, fresh OTP sessions and owner-only recovery',async()=>{
 const db=new PGlite({extensions:{pgcrypto}}),a='aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa',b='bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb',sidA='aaaaaaaa-1111-4111-8111-aaaaaaaaaaaa',sidB='bbbbbbbb-1111-4111-8111-bbbbbbbbbbbb',proof='f'.repeat(72),password='a'.repeat(64),nextPassword='c'.repeat(64);
 const query=async(sql,params=[]) => (await db.query(sql,params)).rows;
 const rpc=async(name,email='a@example.invalid',pass=password,key=proof)=>(await query(`select public.adigunelectplan_${name}($1,$2,$3) as ok`,[key,email,pass]))[0].ok;
 const claims=async(id,email,sid,otp=true)=>{await db.exec('reset role');await query("select set_config('request.jwt.claims',$1,false)",[JSON.stringify({sub:id,email,role:'authenticated',session_id:sid,is_anonymous:false,amr:otp?[{method:'otp',timestamp:Math.floor(Date.now()/1000)}]:[]})]);await db.exec('set role authenticated')};
 try{
 await db.exec(`create role anon;create role authenticated;create schema auth;create schema extensions;create extension pgcrypto with schema extensions;create table auth.users(id uuid primary key);create table auth.sessions(id uuid primary key,user_id uuid not null references auth.users(id),not_after timestamptz);insert into auth.users values('${a}'),('${b}');insert into auth.sessions(id,user_id) values('${sidA}','${a}'),('${sidB}','${b}');create function auth.uid() returns uuid language sql stable as $$select nullif(current_setting('request.jwt.claims',true)::jsonb->>'sub','')::uuid$$;create function auth.jwt() returns jsonb language sql stable as $$select current_setting('request.jwt.claims',true)::jsonb$$;grant usage on schema auth to anon,authenticated;`);
 await db.exec(readFileSync(new URL('../../../supabase/drafts/adigunelectplan_product_accounts.sql',import.meta.url),'utf8'));
 await db.exec(readFileSync(new URL('../../../supabase/drafts/adigunelectplan_ticket_identity.sql',import.meta.url),'utf8'));
 await query('insert into adigunelectplan_private.account_worker_key(proof_hash) values(sha256(convert_to($1,\'UTF8\'))) ',[proof]);
 await claims(a,'a@example.invalid',sidA,false);assert.equal(await rpc('activate_product_account'),false,'no activation without a fresh email OTP');
 await claims(a,'a@example.invalid',sidA);assert.equal(await rpc('activate_product_account','a@example.invalid',password,'x'.repeat(72)),false,'wrong worker proof denied');assert.equal(await rpc('activate_product_account'),true);assert.equal(await rpc('activate_product_account'),false,'duplicate activation does not replace password');
 assert.equal((await query('select public.adigunelectplan_has_verified_product_session() as ok'))[0].ok,false,'registration does not release a verified product session');
 assert.equal(await rpc('verify_product_session','a@example.invalid','b'.repeat(64)),false);assert.equal(await rpc('verify_product_session'),true);assert.equal((await query('select public.adigunelectplan_has_verified_product_session() as ok'))[0].ok,true);
 await claims(b,'b@example.invalid',sidB);assert.equal(await rpc('verify_product_session','a@example.invalid'),false,'B cannot sign in as A');assert.equal(await rpc('activate_product_account','b@example.invalid'),true);assert.equal(await rpc('verify_product_session','b@example.invalid'),true);
 await claims(a,'a@example.invalid',sidA);assert.equal(await rpc('reset_product_password','a@example.invalid',nextPassword),true);assert.equal((await query('select public.adigunelectplan_has_verified_product_session() as ok'))[0].ok,false,'password recovery revokes own product sessions');assert.equal(await rpc('verify_product_session'),false,'old product password denied');assert.equal(await rpc('verify_product_session','a@example.invalid',nextPassword),true);
 await claims(b,'b@example.invalid',sidB);assert.equal((await query('select public.adigunelectplan_has_verified_product_session() as ok'))[0].ok,true,'A recovery does not revoke B');
 try{await query('select * from adigunelectplan_private.product_accounts');assert.fail('password records must not be selectable')}catch(error){assert.equal(error.code,'42501')}
 await db.exec('reset role;set role anon');try{await query('select * from adigunelectplan_private.verified_sessions');assert.fail('anon must not read session records')}catch(error){assert.equal(error.code,'42501')}
 }finally{await db.close()}
});
