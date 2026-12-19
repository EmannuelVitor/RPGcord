-- A mesa pela internet: só o necessário para as pessoas se encontrarem. Nada do conteúdo do jogo.
-- As tabelas não são acessíveis pela API; tudo passa pelas funções abaixo.

create table public.devices (
  owner uuid not null references auth.users on delete cascade,
  key text not null check (key ~ '^[0-9a-f]{64}$'),
  primary key (owner, key)
);

create table public.tables (
  campaign text primary key check (campaign ~ '^[0-9a-f]{32}$'),
  owner uuid not null references auth.users on delete cascade,
  host_key text not null check (host_key ~ '^[0-9a-f]{64}$')
);

create table public.members (
  campaign text not null references public.tables on delete cascade,
  account uuid not null references auth.users on delete cascade,
  primary key (campaign, account)
);

create table public.invites (
  campaign text primary key references public.tables on delete cascade,
  code_hash text not null unique
);

create table public.blocks (
  campaign text not null references public.tables on delete cascade,
  account uuid not null references auth.users on delete cascade,
  primary key (campaign, account)
);

create table public.join_attempts (
  account uuid not null references auth.users on delete cascade,
  at timestamptz not null default now()
);
create index on public.join_attempts (account, at);

alter table public.devices enable row level security;
alter table public.tables enable row level security;
alter table public.members enable row level security;
alter table public.invites enable row level security;
alter table public.blocks enable row level security;
alter table public.join_attempts enable row level security;
revoke all on public.devices, public.tables, public.members, public.invites,
  public.blocks, public.join_attempts from anon, authenticated;

create function public.register_device(device text) returns void
language plpgsql security definer set search_path = '' as $$
declare me uuid := auth.uid();
begin
  if me is null then raise insufficient_privilege; end if;
  if exists (select from public.devices d where d.owner = me and d.key = device) then return; end if;
  if (select count(*) from public.devices d where d.owner = me) >= 20 then
    raise exception 'limite de aparelhos' using errcode = 'check_violation';
  end if;
  insert into public.devices values (me, device) on conflict do nothing;
end $$;

create function public.open_table(campaign text, host_key text) returns void
language plpgsql security definer set search_path = '' as $$
declare me uuid := auth.uid();
begin
  if me is null then raise insufficient_privilege; end if;
  if (select count(*) from public.tables t where t.owner = me) >= 100
     and not exists (select from public.tables t where t.campaign = open_table.campaign) then
    raise exception 'limite de mesas' using errcode = 'check_violation';
  end if;
  insert into public.tables as t values (open_table.campaign, me, open_table.host_key)
    on conflict on constraint tables_pkey
    do update set host_key = excluded.host_key where t.owner = me;
  if not found then raise insufficient_privilege; end if;
end $$;

create function public.owns_table(campaign text) returns void
language plpgsql stable security definer set search_path = '' as $$
begin
  if not exists (
    select from public.tables t where t.campaign = owns_table.campaign and t.owner = auth.uid()
  ) then raise insufficient_privilege; end if;
end $$;

-- 12 símbolos do Base32 de Crockford: 60 bits. Só o hash fica guardado.
create function public.new_invite(campaign text) returns text
language plpgsql security definer set search_path = '' as $$
declare
  noise bytea := extensions.gen_random_bytes(12);
  code text := '';
begin
  perform public.owns_table(campaign);
  for i in 0..11 loop
    code := code || substr('0123456789ABCDEFGHJKMNPQRSTVWXYZ', (get_byte(noise, i) & 31) + 1, 1);
  end loop;
  insert into public.invites values (new_invite.campaign, encode(sha256(convert_to(code, 'UTF8')), 'hex'))
    on conflict on constraint invites_pkey do update set code_hash = excluded.code_hash;
  return code;
end $$;

-- Uma recusa é uma resposta, não uma exceção: a exceção desfaria o registro da tentativa.
create function public.join_table(code text) returns jsonb
language plpgsql security definer set search_path = '' as $$
declare
  me uuid := auth.uid();
  t public.tables;
begin
  if me is null then raise insufficient_privilege; end if;
  -- uma tentativa por vez de cada conta, para o limite valer
  perform pg_advisory_xact_lock(hashtextextended(me::text, 0));
  delete from public.join_attempts a where a.account = me and a.at < now() - interval '1 hour';
  if (select count(*) from public.join_attempts a where a.account = me) >= 10 then
    return jsonb_build_object('error', 'slow');
  end if;
  select tt.* into t from public.tables tt
    join public.invites i on i.campaign = tt.campaign
    where i.code_hash = encode(sha256(convert_to(code, 'UTF8')), 'hex')
    for update of tt;
  if t.campaign is null or t.owner = me then
    insert into public.join_attempts values (me);
    return jsonb_build_object('error', 'invalid');
  end if;
  if exists (select from public.blocks b where b.campaign = t.campaign and b.account = me) then
    insert into public.join_attempts values (me);
    return jsonb_build_object('error', 'blocked');
  end if;
  if not exists (select from public.members m where m.campaign = t.campaign and m.account = me) then
    -- 16 participantes, contando o mestre
    if (select count(*) from public.members m where m.campaign = t.campaign) >= 15 then
      return jsonb_build_object('error', 'full');
    end if;
    insert into public.members values (t.campaign, me);
  end if;
  return jsonb_build_object('campaign', t.campaign, 'host_key', t.host_key);
end $$;

create function public.my_tables() returns table (campaign text, host_key text)
language sql stable security definer set search_path = '' as $$
  select t.campaign, t.host_key from public.tables t
  join public.members m on m.campaign = t.campaign
  where m.account = auth.uid()
$$;

create function public.member_devices(campaign text) returns table (account uuid, key text, name text)
language plpgsql stable security definer set search_path = '' as $$
begin
  perform public.owns_table(campaign);
  return query
    select m.account, d.key, p.name from public.members m
    join public.devices d on d.owner = m.account
    join public.profiles p on p.id = m.account
    where m.campaign = member_devices.campaign;
end $$;

create function public.blocked_accounts(campaign text) returns table (account uuid, name text)
language plpgsql stable security definer set search_path = '' as $$
begin
  perform public.owns_table(campaign);
  return query
    select b.account, p.name from public.blocks b
    join public.profiles p on p.id = b.account
    where b.campaign = blocked_accounts.campaign;
end $$;

create function public.remove_member(campaign text, account uuid, block boolean) returns void
language plpgsql security definer set search_path = '' as $$
begin
  perform public.owns_table(campaign);
  delete from public.members m
    where m.campaign = remove_member.campaign and m.account = remove_member.account;
  if block then
    insert into public.blocks values (remove_member.campaign, remove_member.account)
      on conflict do nothing;
  end if;
end $$;

create function public.unblock(campaign text, account uuid) returns void
language plpgsql security definer set search_path = '' as $$
begin
  perform public.owns_table(campaign);
  delete from public.blocks b where b.campaign = unblock.campaign and b.account = unblock.account;
end $$;

-- Quem pode o quê nos canais do Realtime.
--   mesa:<campanha>                   membro avisa que chegou; o dono escuta
--   mesa:<campanha>:<conta>:<chave>   o dono e aquela conta, enquanto for membro
create function public.table_channel(topic text, sending boolean) returns boolean
language plpgsql stable security definer set search_path = '' as $$
declare
  me uuid := auth.uid();
  parts text[] := string_to_array(topic, ':');
  host uuid;
  member boolean;
begin
  if me is null or parts[1] is distinct from 'mesa' then return false; end if;
  select t.owner into host from public.tables t where t.campaign = parts[2];
  if host is null then return false; end if;
  member := exists (select from public.members m where m.campaign = parts[2] and m.account = me);
  case cardinality(parts)
    when 2 then return case when sending then member else me = host end;
    when 4 then
      if me = host then
        return exists (select from public.members m
          where m.campaign = parts[2] and m.account::text = parts[3]);
      end if;
      return member and me::text = parts[3];
    else return false;
  end case;
end $$;

revoke all on function
  public.register_device(text), public.open_table(text, text), public.owns_table(text),
  public.new_invite(text), public.join_table(text), public.my_tables(),
  public.member_devices(text), public.blocked_accounts(text),
  public.remove_member(text, uuid, boolean), public.unblock(text, uuid),
  public.table_channel(text, boolean)
  from public, anon, authenticated;
grant execute on function
  public.register_device(text), public.open_table(text, text),
  public.new_invite(text), public.join_table(text), public.my_tables(),
  public.member_devices(text), public.blocked_accounts(text),
  public.remove_member(text, uuid, boolean), public.unblock(text, uuid),
  public.table_channel(text, boolean)
  to authenticated;

create policy "recebe da mesa" on realtime.messages
  for select to authenticated
  using (extension = 'broadcast' and public.table_channel((select realtime.topic()), false));
create policy "envia para a mesa" on realtime.messages
  for insert to authenticated
  with check (extension = 'broadcast' and public.table_channel((select realtime.topic()), true));
