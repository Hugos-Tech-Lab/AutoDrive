-- AutoDrive: user profiles and roles.
--
-- Every account is a `player`. Lab workers are promoted by hand (they will get
-- manual vehicle control), either with `select public.set_user_role(...)` as a
-- lab worker, or directly in the SQL editor:
--
--   update public.profiles set role = 'lab_worker' where username = 'hugo';
--
-- The role reaches the client as the `user_role` claim in the access token,
-- added by `public.custom_access_token_hook`. After applying this file, enable
-- the hook in the dashboard: Authentication -> Hooks -> Customize Access Token
-- (JWT) Claims -> public.custom_access_token_hook.
--
-- Safe to run more than once.

-- Role type --------------------------------------------------------------------

do $$
begin
  if not exists (select 1 from pg_type where typname = 'app_role') then
    create type public.app_role as enum ('player', 'lab_worker');
  end if;
end
$$;

-- Profiles ---------------------------------------------------------------------

create table if not exists public.profiles (
  id         uuid primary key references auth.users (id) on delete cascade,
  username   text not null check (username ~ '^[A-Za-z0-9_]{3,20}$'),
  role       public.app_role not null default 'player',
  created_at timestamptz not null default now()
);

-- If `profiles` already existed (from a Supabase starter template, for
-- example), `create table if not exists` left it as it was. Add the columns it
-- lacks; the usernames and their rules are repaired after the backfill below.
alter table public.profiles add column if not exists username text;
alter table public.profiles add column if not exists role public.app_role not null default 'player';
alter table public.profiles add column if not exists created_at timestamptz not null default now();

-- Usernames are unique regardless of case ("Hugo" and "hugo" clash).
create unique index if not exists profiles_username_lower_key
  on public.profiles (lower(username));

-- Turns whatever the user typed into a valid, unused username.
create or replace function public.make_username(raw text, uid uuid)
returns text
language plpgsql
stable
set search_path = ''
as $$
declare
  base text := left(regexp_replace(coalesce(raw, ''), '[^A-Za-z0-9_]', '', 'g'), 20);
  candidate text;
begin
  if length(base) < 3 then
    base := 'player_' || left(replace(uid::text, '-', ''), 8);
  end if;

  candidate := base;
  if exists (select 1 from public.profiles p where lower(p.username) = lower(candidate)) then
    candidate := left(base, 15) || '_' || left(replace(uid::text, '-', ''), 4);
  end if;

  return candidate;
end;
$$;

-- Create a profile for every new account.
-- Signup sends the chosen username as `display_name` in the user metadata.
-- A clean username that is already taken fails the signup, so the client can
-- tell the user (it checks first, so this only happens on a race).
create or replace function public.handle_new_user()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
declare
  wanted text := new.raw_user_meta_data ->> 'display_name';
begin
  if wanted is not null and wanted ~ '^[A-Za-z0-9_]{3,20}$' then
    insert into public.profiles (id, username) values (new.id, wanted);
  else
    insert into public.profiles (id, username)
    values (new.id, public.make_username(wanted, new.id));
  end if;
  return new;
end;
$$;

drop trigger if exists on_auth_user_created on auth.users;
create trigger on_auth_user_created
  after insert on auth.users
  for each row execute function public.handle_new_user();

-- Backfill accounts that existed before this migration, one at a time so
-- make_username sees the names already taken.
do $$
declare
  u record;
begin
  for u in
    select au.id, au.raw_user_meta_data ->> 'display_name' as display_name
    from auth.users au
    where not exists (select 1 from public.profiles p where p.id = au.id)
    order by au.created_at
  loop
    insert into public.profiles (id, username)
    values (u.id, public.make_username(u.display_name, u.id));
  end loop;
end
$$;

-- Repair profiles from an older `profiles` table: give a username to those
-- without one, and replace any that break the username rules, from the
-- signup display name where possible. One at a time, like the backfill.
do $$
declare
  u record;
begin
  for u in
    select p.id, au.raw_user_meta_data ->> 'display_name' as display_name
    from public.profiles p
    join auth.users au on au.id = p.id
    where p.username is null
       or p.username !~ '^[A-Za-z0-9_]{3,20}$'
    order by au.created_at
  loop
    update public.profiles
    set username = public.make_username(u.display_name, u.id)
    where id = u.id;
  end loop;
end
$$;

-- Then enforce the rules the table definition above would have set.
alter table public.profiles alter column username set not null;

do $$
begin
  if not exists (
    select 1 from pg_constraint
    where conrelid = 'public.profiles'::regclass
      and conname = 'profiles_username_check'
  ) then
    alter table public.profiles
      add constraint profiles_username_check check (username ~ '^[A-Za-z0-9_]{3,20}$');
  end if;
end
$$;

-- Internal helpers, not callable through the API.
revoke execute on function public.make_username(text, uuid) from public, anon, authenticated;
revoke execute on function public.handle_new_user() from public, anon, authenticated;

-- Access rules -----------------------------------------------------------------

alter table public.profiles enable row level security;

-- Everyone can read profiles (usernames appear on the leaderboard).
drop policy if exists "Profiles are public" on public.profiles;
create policy "Profiles are public"
  on public.profiles for select
  to anon, authenticated
  using (true);

-- Clients cannot write profiles directly; the trigger and the functions here do.
revoke insert, update, delete on public.profiles from anon, authenticated;

-- Lab workers can promote or demote other accounts.
create or replace function public.set_user_role(target uuid, new_role public.app_role)
returns void
language plpgsql
security definer
set search_path = ''
as $$
begin
  if not exists (
    select 1 from public.profiles
    where id = auth.uid() and role = 'lab_worker'
  ) then
    raise exception 'Only lab workers can change roles' using errcode = '42501';
  end if;

  update public.profiles set role = new_role where id = target;
end;
$$;

revoke execute on function public.set_user_role(uuid, public.app_role) from public, anon;
grant execute on function public.set_user_role(uuid, public.app_role) to authenticated;

-- Access token hook ------------------------------------------------------------

create or replace function public.custom_access_token_hook(event jsonb)
returns jsonb
language plpgsql
stable
as $$
declare
  claims jsonb := event -> 'claims';
  found_role public.app_role;
begin
  select p.role into found_role
  from public.profiles p
  where p.id = (event ->> 'user_id')::uuid;

  claims := jsonb_set(claims, '{user_role}', to_jsonb(coalesce(found_role::text, 'player')));
  return jsonb_set(event, '{claims}', claims);
end;
$$;

grant usage on schema public to supabase_auth_admin;
grant execute on function public.custom_access_token_hook(jsonb) to supabase_auth_admin;
revoke execute on function public.custom_access_token_hook(jsonb) from authenticated, anon, public;

grant select on table public.profiles to supabase_auth_admin;
drop policy if exists "Auth server reads roles" on public.profiles;
create policy "Auth server reads roles"
  on public.profiles for select
  to supabase_auth_admin
  using (true);
