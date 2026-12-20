-- Additive, review before installation. Only the product worker supplies tickets.
begin;
create table adigunelectplan_private.project_files (
  owner_id uuid not null references adigunelectplan_private.product_accounts(user_id) on delete cascade,
  project_id uuid not null default gen_random_uuid(),
  title text not null check (char_length(title) between 1 and 120 and title !~ '[[:cntrl:]]'),
  revision bigint not null default 1 check (revision>0),
  changed_at timestamptz not null default statement_timestamp(),
  packed text not null check (octet_length(packed) between 23 and 2097152),
  primary key (owner_id,project_id)
);
create table adigunelectplan_private.display_profiles (
  owner_id uuid primary key references adigunelectplan_private.product_accounts(user_id) on delete cascade,
  display_name text not null check (char_length(display_name) between 1 and 80 and display_name !~ '[[:cntrl:]]'),
  revision bigint not null default 1 check (revision>0)
);
alter table adigunelectplan_private.project_files enable row level security;
alter table adigunelectplan_private.display_profiles enable row level security;
revoke all on adigunelectplan_private.project_files,adigunelectplan_private.display_profiles from public,anon,authenticated;

create function adigunelectplan_private.workspace(worker_proof text, ticket_id uuid, request_data jsonb)
returns jsonb language plpgsql volatile security definer set search_path=''
as $$
declare
  subject uuid;
  action_name text := request_data->>'action';
  item uuid;
  wanted bigint;
  label text := btrim(request_data->>'name');
  content text := request_data->>'packed';
  rev bigint;
  summary jsonb;
  invalid constant jsonb := '{"error":"invalid-request"}';
  denied constant jsonb := '{"error":"sign-in-required"}';
  conflict constant jsonb := '{"error":"revision-conflict"}';
begin
  subject := adigunelectplan_private.account_ticket_owner(worker_proof,ticket_id);
  if subject is null then return denied; end if;
  -- Serialize edits and quota checks for one member only. Recheck after a wait.
  perform 1 from adigunelectplan_private.product_accounts where user_id=subject for update;
  if not found or adigunelectplan_private.account_ticket_owner(worker_proof,ticket_id) is distinct from subject
    or not exists(select 1 from auth.users u where u.id=subject and u.is_anonymous is not true)
    then return denied; end if;
  if jsonb_typeof(request_data) is distinct from 'object' or action_name is null then return invalid; end if;
  if request_data - array['action','id','revision','name','packed'] <> '{}'::jsonb then return invalid; end if;

  if action_name='list' then
    select coalesce(jsonb_agg(jsonb_build_object('id',project_id,'name',title,'revision',revision,
      'modified',changed_at,'bytes',octet_length(packed)) order by changed_at desc,project_id),'[]'::jsonb)
      into summary from adigunelectplan_private.project_files where owner_id=subject;
    return jsonb_build_object('projects',summary);
  elsif action_name='profile' then
    select jsonb_build_object('name',display_name,'revision',revision) into summary
      from adigunelectplan_private.display_profiles where owner_id=subject;
    return coalesce(summary,'{"name":"","revision":0}'::jsonb);
  end if;
  if action_name in ('create','rename','set-profile') and (
    jsonb_typeof(request_data->'name') is distinct from 'string' or label='' or label ~ '[[:cntrl:]]'
    or char_length(label)>case when action_name='set-profile' then 80 else 120 end
  ) then return invalid; end if;
  if action_name in ('save','rename','delete','set-profile') then
    if jsonb_typeof(request_data->'revision') is distinct from 'number'
       or (request_data->>'revision') !~ '^[0-9]{1,15}$' then return invalid; end if;
    wanted := (request_data->>'revision')::bigint;
  end if;
  if action_name='set-profile' then
    if wanted=0 then
      insert into adigunelectplan_private.display_profiles(owner_id,display_name) values(subject,label)
        on conflict do nothing returning revision into rev;
    else
      update adigunelectplan_private.display_profiles set display_name=label,revision=revision+1
        where owner_id=subject and revision=wanted returning revision into rev;
    end if;
    if rev is null then return conflict; end if;
    return jsonb_build_object('name',label,'revision',rev);
  end if;
  if action_name in ('open','save','rename','delete') then
    if (request_data->>'id') is null or (request_data->>'id') !~ '^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$'
      then return invalid; end if;
    item := (request_data->>'id')::uuid;
    select revision into rev from adigunelectplan_private.project_files where owner_id=subject and project_id=item;
    if not found then return '{"error":"not-found"}'::jsonb; end if;
    if action_name='open' then
      select jsonb_build_object('id',project_id,'name',title,'revision',revision,'packed',packed)
        into summary from adigunelectplan_private.project_files where owner_id=subject and project_id=item;
      return summary;
    end if;
    if rev<>wanted then return conflict; end if;
  end if;
  if action_name in ('create','save') then
    if jsonb_typeof(request_data->'packed') is distinct from 'string' or octet_length(content) not between 23 and 2097152
      or content !~ '^oec-deflate-base64:[A-Za-z0-9+/]+={0,2}$' then return invalid; end if;
    if (select count(*)>=100 or coalesce(sum(octet_length(packed)),0)+octet_length(content)>20971520
        from adigunelectplan_private.project_files where owner_id=subject and project_id is distinct from item)
      then return '{"error":"storage-limit"}'::jsonb; end if;
  end if;
  case action_name
    when 'create' then
      insert into adigunelectplan_private.project_files(owner_id,title,packed) values(subject,label,content)
        returning project_id,revision into item,rev;
    when 'save' then
      update adigunelectplan_private.project_files set packed=content,revision=revision+1,changed_at=clock_timestamp()
        where owner_id=subject and project_id=item and revision=wanted returning revision into rev;
    when 'rename' then
      update adigunelectplan_private.project_files set title=label,revision=revision+1,changed_at=clock_timestamp()
        where owner_id=subject and project_id=item and revision=wanted returning revision into rev;
    when 'delete' then
      delete from adigunelectplan_private.project_files where owner_id=subject and project_id=item and revision=wanted;
      return jsonb_build_object('deleted',item);
    else return invalid;
  end case;
  return jsonb_build_object('id',item,'revision',rev);
end;
$$;
create function public.adigunelectplan_workspace(worker_proof text,ticket_id uuid,request_data jsonb)
returns jsonb language sql volatile security invoker set search_path=''
as $$ select adigunelectplan_private.workspace(worker_proof,ticket_id,request_data); $$;
revoke all on function adigunelectplan_private.workspace(text,uuid,jsonb),public.adigunelectplan_workspace(text,uuid,jsonb)
  from public,anon,authenticated;
grant execute on function adigunelectplan_private.workspace(text,uuid,jsonb),public.adigunelectplan_workspace(text,uuid,jsonb)
  to anon;
commit;
