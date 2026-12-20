-- 64x64 RGB thumbnails only. No original photos, filenames, EXIF or external URLs.
begin;
create table adigunelectplan_private.profile_pictures (
  owner_id uuid primary key references adigunelectplan_private.product_accounts(user_id) on delete cascade,
  pixels bytea not null check(octet_length(pixels)=12288)
);
alter table adigunelectplan_private.profile_pictures enable row level security;
revoke all on adigunelectplan_private.profile_pictures from public,anon,authenticated;

create function adigunelectplan_private.picture(worker_proof text,ticket_id uuid,request_data jsonb)
returns jsonb language plpgsql volatile security definer set search_path=''
as $$
declare
  member uuid := adigunelectplan_private.account_ticket_owner(worker_proof,ticket_id);
  op text := request_data->>'action';
  data text := request_data->>'pixels';
  denied constant jsonb := '{"error":"sign-in-required"}';
begin
  if member is null then return denied; end if;
  perform 1 from adigunelectplan_private.product_accounts where user_id=member for update;
  if not found or adigunelectplan_private.account_ticket_owner(worker_proof,ticket_id) is distinct from member
     or not exists(select 1 from auth.users where id=member and is_anonymous is not true)
     then return denied; end if;
  if op='set-picture' and request_data=jsonb_build_object('action',op,'pixels',data)
     and octet_length(data)=24576 and data !~ '[^a-f0-9]' then
    insert into adigunelectplan_private.profile_pictures values(member,pg_catalog.decode(data,'hex'))
      on conflict(owner_id) do update set pixels=excluded.pixels;
  elsif request_data='{"action":"remove-picture"}'::jsonb then
    delete from adigunelectplan_private.profile_pictures where owner_id=member;
  elsif request_data is distinct from '{"action":"picture"}'::jsonb then
    return '{"error":"invalid-request"}'::jsonb;
  end if;
  return jsonb_build_object('pixels',(select pg_catalog.encode(pixels,'hex')
    from adigunelectplan_private.profile_pictures where owner_id=member));
end;
$$;
create function public.adigunelectplan_picture(worker_proof text,ticket_id uuid,request_data jsonb)
returns jsonb language sql volatile security invoker set search_path=''
as $$ select adigunelectplan_private.picture(worker_proof,ticket_id,request_data); $$;
revoke all on function adigunelectplan_private.picture(text,uuid,jsonb),public.adigunelectplan_picture(text,uuid,jsonb) from public,anon,authenticated;
grant execute on function adigunelectplan_private.picture(text,uuid,jsonb),public.adigunelectplan_picture(text,uuid,jsonb) to anon;
commit;
