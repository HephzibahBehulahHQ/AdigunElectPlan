-- Additive product-only identity lookup. Existing baseline migrations must not be replayed.
begin;
do $$ begin
 if pg_catalog.to_regprocedure('public.adigunelectplan_account_ticket_owner(text,uuid)') is not null
 or pg_catalog.to_regprocedure('adigunelectplan_private.account_ticket_owner(text,uuid)') is not null then
  raise exception 'ElectPlan ticket identity function already exists; review instead of replaying';
 end if;
end $$;
create function adigunelectplan_private.account_ticket_owner(worker_proof text,ticket_id uuid)
returns uuid language plpgsql stable security definer set search_path = ''
as $$
declare subject uuid;
begin
 if adigunelectplan_private.worker_is_authorized(worker_proof) is not true then return null; end if;
 if adigunelectplan_private.account_ticket(worker_proof,'check',ticket_id,null) is not true then return null; end if;
 select verified.user_id into subject
 from adigunelectplan_private.account_tickets ticket
 join adigunelectplan_private.verified_sessions verified on verified.session_id=ticket.verified_session_id
 join auth.users account_user on account_user.id=verified.user_id and account_user.email_confirmed_at is not null
 join auth.sessions provider on provider.id=verified.session_id and provider.user_id=verified.user_id
 join adigunelectplan_private.product_accounts account on account.user_id=verified.user_id
 where ticket.id=ticket_id and verified.expires_at>pg_catalog.statement_timestamp()
 and (provider.not_after is null or provider.not_after>pg_catalog.statement_timestamp());
 return subject;
end;
$$;
create function public.adigunelectplan_account_ticket_owner(worker_proof text,ticket_id uuid)
returns uuid language sql stable security invoker set search_path = ''
as $$ select adigunelectplan_private.account_ticket_owner(worker_proof,ticket_id); $$;
revoke all on function adigunelectplan_private.account_ticket_owner(text,uuid),public.adigunelectplan_account_ticket_owner(text,uuid) from public,anon,authenticated;
grant execute on function adigunelectplan_private.account_ticket_owner(text,uuid),public.adigunelectplan_account_ticket_owner(text,uuid) to anon;
commit;
