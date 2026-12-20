-- AutoDrive: API keys for uploading scripts.
--
-- Each player can have one key, made on the SCRIPT -> API KEY page. A key
-- looks like `adk_` followed by 64 hex characters. Only its SHA-256 hash is
-- stored, so the key itself is shown once, when it is created, and never
-- again. To get a new one, revoke the old key first.
--
-- The upload service checks a key with `public.verify_api_key(key)` using the
-- service role; it returns one row with the owner's user id and username, or
-- no rows for an unknown key.
--
-- Safe to run more than once.

create extension if not exists pgcrypto with schema extensions;

-- Keys -------------------------------------------------------------------------

create table if not exists public.api_keys (
  id           uuid primary key default gen_random_uuid(),
  -- One key per player.
  user_id      uuid not null unique references auth.users (id) on delete cascade,
  -- The start of the key (`adk_` and 8 characters), so players can recognise
  -- it.
  prefix       text not null,
  key_hash     bytea not null unique,
  created_at   timestamptz not null default now(),
  last_used_at timestamptz
);

-- Earlier drafts of this file allowed several named keys per player.
alter table public.api_keys drop column if exists name;
drop index if exists public.api_keys_user_id_idx;
create unique index if not exists api_keys_user_id_key on public.api_keys (user_id);
drop function if exists public.create_api_key(text);
drop function if exists public.api_key_limit();

-- Access rules -----------------------------------------------------------------

alter table public.api_keys enable row level security;

-- Players see their own key, but never its hash.
revoke all on public.api_keys from anon, authenticated;
grant select (id, prefix, created_at, last_used_at) on public.api_keys to authenticated;
grant delete on public.api_keys to authenticated;

drop policy if exists "Players read their own keys" on public.api_keys;
create policy "Players read their own keys"
  on public.api_keys for select
  to authenticated
  using (user_id = (select auth.uid()));

-- Revoking the key deletes it.
drop policy if exists "Players revoke their own keys" on public.api_keys;
create policy "Players revoke their own keys"
  on public.api_keys for delete
  to authenticated
  using (user_id = (select auth.uid()));

-- Creating the key -------------------------------------------------------------

-- Returns the new key. This is the only time it can be read.
create or replace function public.create_api_key()
returns text
language plpgsql
volatile
security definer
set search_path = ''
as $$
declare
  uid uuid := auth.uid();
  new_key text;
begin
  if uid is null then
    raise exception 'Sign in to create an API key.' using errcode = '42501';
  end if;

  new_key := 'adk_' || encode(extensions.gen_random_bytes(32), 'hex');

  -- The unique user_id also stops two quick clicks from making two keys.
  insert into public.api_keys (user_id, prefix, key_hash)
  values (uid, left(new_key, 12), sha256(convert_to(new_key, 'UTF8')));

  return new_key;
exception
  when unique_violation then
    raise exception 'You already have an API key. Revoke it to make a new one.'
      using errcode = 'P0001';
end;
$$;

revoke execute on function public.create_api_key() from public, anon;
grant execute on function public.create_api_key() to authenticated;

-- Checking a key (for the upload service) ---------------------------------------

-- Marks the key as used and returns one row with its owner's user id and
-- username, or no rows when the key is unknown (or was revoked). The username
-- is null if the owner has no profile.
--
-- Earlier versions returned only the user id, and a function's return type
-- cannot be changed in place.
drop function if exists public.verify_api_key(text);
create function public.verify_api_key(key text)
returns table (user_id uuid, username text)
language sql
volatile
security definer
set search_path = ''
as $$
  with used as (
    update public.api_keys k
    set last_used_at = now()
    where k.key_hash = sha256(convert_to(coalesce(key, ''), 'UTF8'))
    returning k.user_id
  )
  select used.user_id, p.username
  from used
  left join public.profiles p on p.id = used.user_id;
$$;

revoke execute on function public.verify_api_key(text) from public, anon, authenticated;
grant execute on function public.verify_api_key(text) to service_role;
