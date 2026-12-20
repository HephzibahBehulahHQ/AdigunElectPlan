-- First installation only. No material is returned to the operator.
do $install$
declare
    signing text;
    proof text;
begin
    lock table adigunelectplan_private.account_worker_key in access exclusive mode;
    if exists (select from adigunelectplan_private.account_worker_key)
       or exists (select from adigunelectplan_private.product_accounts) then
        raise exception 'ElectPlan is already initialized';
    end if;
    signing := encode(extensions.gen_random_bytes(36),'hex');
    proof := encode(extensions.gen_random_bytes(36),'hex');
    perform vault.create_secret(jsonb_build_object('accountSecret',signing,'workerProof',proof)::text,
        'adigunelectplan_accounts_v1','AdigunElectPlan account worker only');
    insert into adigunelectplan_private.account_worker_key(proof_hash)
        values (sha256(convert_to(proof,'UTF8')));
end
$install$;
