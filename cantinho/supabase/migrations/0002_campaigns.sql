-- A cópia de cada campanha enviada pelo mestre. Cada conta só enxerga as suas.
create table public.campaigns (
  owner uuid not null default auth.uid() references auth.users on delete cascade,
  id text not null check (id ~ '^[0-9a-f]{32}$'),
  name text not null check (char_length(name) between 1 and 80),
  version bigint not null check (version > 0),
  body text not null check (octet_length(body) <= 8388608),
  digest text not null check (digest ~ '^[0-9a-f]{64}$'),
  updated_at timestamptz not null default now(),
  primary key (owner, id)
);

alter table public.campaigns enable row level security;
revoke all on public.campaigns from anon, authenticated;
grant select, delete on public.campaigns to authenticated;
grant insert (id, name, version, body, digest) on public.campaigns to authenticated;
grant update (name, version, body, digest) on public.campaigns to authenticated;

create policy "le as proprias campanhas" on public.campaigns
  for select to authenticated using ((select auth.uid()) = owner);
create policy "cria as proprias campanhas" on public.campaigns
  for insert to authenticated with check ((select auth.uid()) = owner);
create policy "atualiza as proprias campanhas" on public.campaigns
  for update to authenticated using ((select auth.uid()) = owner) with check ((select auth.uid()) = owner);
create policy "apaga as proprias campanhas" on public.campaigns
  for delete to authenticated using ((select auth.uid()) = owner);

create function public.limit_campaigns() returns trigger
language plpgsql set search_path = '' as $$
begin
  if (select count(*) from public.campaigns where owner = new.owner) >= 100 then
    raise exception 'limite de campanhas' using errcode = 'check_violation';
  end if;
  return new;
end $$;

create trigger limit_campaigns before insert on public.campaigns
  for each row execute function public.limit_campaigns();

-- Imagens, pelo conteúdo, numa pasta por conta. Não se altera: o nome é o hash.
insert into storage.buckets (id, name, public, file_size_limit, allowed_mime_types)
  values ('images', 'images', false, 3145728, array['image/webp']);

create policy "le as proprias imagens" on storage.objects
  for select to authenticated
  using (bucket_id = 'images' and (storage.foldername(name))[1] = (select auth.uid())::text);
create policy "envia as proprias imagens" on storage.objects
  for insert to authenticated
  with check (bucket_id = 'images' and (storage.foldername(name))[1] = (select auth.uid())::text);
create policy "apaga as proprias imagens" on storage.objects
  for delete to authenticated
  using (bucket_id = 'images' and (storage.foldername(name))[1] = (select auth.uid())::text);
