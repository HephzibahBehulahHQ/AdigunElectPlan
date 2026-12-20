// Product-owned Edge entry; deployed version and acceptance are recorded separately.
import core from './account-core.mjs';
import {createEdgeAccountHandler, PROVIDER_ORIGIN} from './edge-transport.mjs';
import {productServerEnvironment} from './provider-adapter.mjs';
const env=productServerEnvironment({providerURL:Deno.env.get('SUPABASE_URL'),publicKey:Deno.env.get('SUPABASE_ANON_KEY'),
  accountSecret:Deno.env.get('ADIGUNELECTPLAN_ACCOUNT_SECRET'),workerProof:Deno.env.get('ADIGUNELECTPLAN_ACCOUNT_RPC_PROOF'),
  privateWorkspaceEnabled:Deno.env.get('ADIGUNELECTPLAN_PRIVATE_WORKSPACE_ENABLED')==='true'});
const handle = createEdgeAccountHandler({core,env});
Deno.serve(req => {
  const incoming = new URL(req.url);
  const canonical = new URL(PROVIDER_ORIGIN);
  canonical.pathname = incoming.pathname === '/' ? '/functions/v1/adigunelectplan-accounts' : incoming.pathname === '/workspace' ? '/functions/v1/adigunelectplan-accounts/workspace' : incoming.pathname;
  canonical.search = incoming.search;
  return handle(new Request(canonical, req));
});
