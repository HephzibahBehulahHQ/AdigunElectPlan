// The server loads only this product's binding. The database connection is
// closed before dispatch. No caller-supplied values enter the configuration query.
import postgres from 'npm:postgres@3.4.7';
import core from './account-core.mjs';
import {createEdgeAccountHandler, PRODUCT_ORIGIN, PROVIDER_ORIGIN} from './edge-transport.mjs';
import {productServerEnvironment} from './provider-adapter.mjs';

async function configure() {
  const providerURL = Deno.env.get('SUPABASE_URL');
  if (providerURL !== PROVIDER_ORIGIN) throw new Error('Unconfigured');
  const db = postgres(Deno.env.get('SUPABASE_DB_URL')!, {
    prepare:false, max:1, connect_timeout:5, onnotice:()=>{}
  });
  try {
    const [row] = await db`select decrypted_secret::jsonb as config from vault.decrypted_secrets
      where name='adigunelectplan_accounts_v1'`;
    const env = productServerEnvironment({
      providerURL, publicKey:Deno.env.get('SUPABASE_ANON_KEY'),
      accountSecret:row.config.accountSecret, workerProof:row.config.workerProof,
      privateWorkspaceEnabled:true
    });
    return createEdgeAccountHandler({core,env});
  } finally {
    await db.end({timeout:1});
  }
}

let ready: ReturnType<typeof configure> | undefined;
Deno.serve(async req => {
  if(req.headers.get('Origin') !== PRODUCT_ORIGIN) return new Response(null,{status:403});
  try {
    const handle = await (ready ??= configure());
    const incoming = new URL(req.url);
    const canonical = new URL(PROVIDER_ORIGIN);
    canonical.pathname = incoming.pathname === '/' ? '/functions/v1/adigunelectplan-accounts' : incoming.pathname === '/workspace' ? '/functions/v1/adigunelectplan-accounts/workspace' : incoming.pathname;
    canonical.search = incoming.search;
    return await handle(new Request(canonical,req));
  } catch {
    ready = undefined;
    return Response.json({error:'account-unavailable'},{status:503,headers:{
      'Cache-Control':'no-store','Access-Control-Allow-Origin':PRODUCT_ORIGIN
    }});
  }
});
