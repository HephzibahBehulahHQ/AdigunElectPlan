// Server-only adapter; no credential is returned in a browser response.
const PROVIDER = 'https://fqcbfnktdvqojyezxeis.supabase.co';
const ALLOWED = new Set(['adigunelectplan_guest_trial_status','adigunelectplan_account_rate_limit','adigunelectplan_account_ticket','adigunelectplan_account_ticket_owner','adigunelectplan_workspace','adigunelectplan_picture']);
export function productServerEnvironment({providerURL, publicKey, accountSecret, workerProof, privateWorkspaceEnabled=false, fetcher=fetch}) {
  if (providerURL !== PROVIDER || typeof publicKey !== 'string' || !publicKey ||
    !/^[a-f0-9]{72}$/.test(accountSecret || '') || !/^[a-f0-9]{72}$/.test(workerProof || ''))
    throw Error('PRODUCT_ACCOUNT_SERVER_CONFIGURATION_REQUIRED');
  async function rpc(name, data, accessToken) {
    if (!ALLOWED.has(name)) throw Error('PRODUCT_ACCOUNT_RPC_NOT_ALLOWED');
    const headers={apikey:publicKey,'Content-Type':'application/json','Content-Profile':'public'};
    if(accessToken) headers.Authorization='Bearer '+accessToken;
    const response=await fetcher(PROVIDER+'/rest/v1/rpc/'+name,{method:'POST',headers,
      body:JSON.stringify({...data,worker_proof:workerProof}),redirect:'error',signal:AbortSignal.timeout(10000)});
    if(!response.ok)throw Error('PRODUCT_ACCOUNT_PROVIDER_UNAVAILABLE');
    return response.json();
  }
  return {SUPABASE_URL:PROVIDER,SUPABASE_PUBLISHABLE_KEY:publicKey,ACCOUNT_SECRET:accountSecret,ACCOUNT_RPC_PROOF:workerProof,
    PRIVATE_WORKSPACE_ENABLED:privateWorkspaceEnabled===true,
    workspace:(id,data)=>rpc(['picture','set-picture','remove-picture'].includes(data.action)?'adigunelectplan_picture':'adigunelectplan_workspace',{ticket_id:id,request_data:data}),
    ACCOUNT_LIMITER:{async limit({key}){return {success:(await rpc('adigunelectplan_account_rate_limit',{bucket_name:key}))===true};}},
    GUEST_TRIALS:{read:key=>rpc('adigunelectplan_guest_trial_status',{installation_key:key,allow_start:false}),
      claim:key=>rpc('adigunelectplan_guest_trial_status',{installation_key:key,allow_start:true})},
    PRODUCT_SESSIONS:{
      owner:id=>rpc('adigunelectplan_account_ticket_owner',{ticket_id:id}),
      issue:(id,expiresAt,accessToken)=>rpc('adigunelectplan_account_ticket',{operation:'issue',ticket_id:id,deadline_ms:expiresAt},accessToken),
      active:id=>rpc('adigunelectplan_account_ticket',{operation:'check',ticket_id:id,deadline_ms:null}),
      revoke:id=>rpc('adigunelectplan_account_ticket',{operation:'revoke',ticket_id:id,deadline_ms:null})
    }};
}
