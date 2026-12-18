-- Acesso só por convite. Quem está em `access` usa a nuvem e a mesa; o resto, não.
-- O primeiro super admin é marcado direto no banco (o e-mail não vem para o repositório).

create table public.access (
  account uuid primary key references auth.users on delete cascade,
  admin boolean not null default false,
  can_invite boolean not null default false
);

-- Um código por pessoa; só o hash fica guardado.
create table public.app_invites (
  code_hash text primary key,
  author uuid not null references auth.users on delete cascade,
  used_by uuid references auth.users on delete set null,
  used_at timestamptz
);

alter table public.access enable row level security;
alter table public.app_invites enable row level security;
revoke all on public.access, public.app_invites from anon, authenticated;

create function public.allowed() returns boolean
language sql stable security definer set search_path = '' as $$
  select exists (select from public.access a where a.account = auth.uid())
$$;

create function public.my_access() returns jsonb
language sql stable security definer set search_path = '' as $$
  select coalesce(
    (select jsonb_build_object('allowed', true, 'can_invite', a.can_invite, 'admin', a.admin)
       from public.access a where a.account = auth.uid()),
    jsonb_build_object('allowed', false, 'can_invite', false, 'admin', false))
$$;

create function public.new_app_invite() returns text
language plpgsql security definer set search_path = '' as $$
declare
  noise bytea := extensions.gen_random_bytes(12);
  code text := '';
begin
  if not exists (select from public.access a where a.account = auth.uid() and a.can_invite) then
    raise insufficient_privilege;
  end if;
  for i in 0..11 loop
    code := code || substr('0123456789ABCDEFGHJKMNPQRSTVWXYZ', (get_byte(noise, i) & 31) + 1, 1);
  end loop;
  insert into public.app_invites (code_hash, author)
    values (encode(sha256(convert_to(code, 'UTF8')), 'hex'), auth.uid());
  return code;
end $$;

-- Recusa é resposta, não exceção, para a tentativa ficar registrada (mesmo limite das mesas).
create function public.redeem_app_invite(code text) returns jsonb
language plpgsql security definer set search_path = '' as $$
declare me uuid := auth.uid();
begin
  if me is null then raise insufficient_privilege; end if;
  if public.allowed() then return '{}'::jsonb; end if;
  perform pg_advisory_xact_lock(hashtextextended(me::text, 0));
  delete from public.join_attempts a where a.account = me and a.at < now() - interval '1 hour';
  if (select count(*) from public.join_attempts a where a.account = me) >= 10 then
    return jsonb_build_object('error', 'slow');
  end if;
  update public.app_invites i set used_by = me, used_at = now()
    where i.code_hash = encode(sha256(convert_to(code, 'UTF8')), 'hex') and i.used_at is null;
  if not found then
    insert into public.join_attempts values (me);
    return jsonb_build_object('error', 'invalid');
  end if;
  insert into public.access (account) values (me);
  return '{}'::jsonb;
end $$;

create function public.require_admin() returns void
language plpgsql stable security definer set search_path = '' as $$
begin
  if not exists (select from public.access a where a.account = auth.uid() and a.admin) then
    raise insufficient_privilege;
  end if;
end $$;

create function public.people() returns table (account uuid, name text, can_invite boolean, admin boolean)
language plpgsql stable security definer set search_path = '' as $$
begin
  perform public.require_admin();
  return query
    select a.account, p.name, a.can_invite, a.admin from public.access a
    join public.profiles p on p.id = a.account
    order by p.name;
end $$;

create function public.set_can_invite(account uuid, allow boolean) returns void
language plpgsql security definer set search_path = '' as $$
begin
  perform public.require_admin();
  update public.access a set can_invite = allow
    where a.account = set_can_invite.account and not a.admin;
end $$;

revoke all on function
  public.allowed(), public.my_access(), public.new_app_invite(), public.redeem_app_invite(text),
  public.require_admin(), public.people(), public.set_can_invite(uuid, boolean)
  from public, anon, authenticated;
grant execute on function
  public.allowed(), public.my_access(), public.new_app_invite(), public.redeem_app_invite(text),
  public.people(), public.set_can_invite(uuid, boolean)
  to authenticated;

-- Regras restritivas: somam-se às que já existem.
create policy "so com acesso" on public.campaigns as restrictive
  for all to authenticated using (public.allowed()) with check (public.allowed());
create policy "so com acesso" on storage.objects as restrictive
  for all to authenticated using (public.allowed()) with check (public.allowed());
create policy "so com acesso" on realtime.messages as restrictive
  for all to authenticated using (public.allowed()) with check (public.allowed());

-- As funções das mesas passam por cima do RLS: a trava fica no que elas gravam.
create function public.require_access() returns trigger
language plpgsql security definer set search_path = '' as $$
begin
  if auth.uid() is not null and not public.allowed() then raise insufficient_privilege; end if;
  return new;
end $$;

revoke all on function public.require_access() from public, anon, authenticated;

create trigger require_access before insert on public.devices
  for each row execute function public.require_access();
create trigger require_access before insert on public.tables
  for each row execute function public.require_access();
create trigger require_access before insert on public.members
  for each row execute function public.require_access();
