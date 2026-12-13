begin;
create table if not exists public.alpha_store_achievements (
  user_id uuid primary key references auth.users(id) on delete cascade,
  achievements text[] not null default '{}'::text[],
  updated_at timestamptz not null default now()
);
alter table public.alpha_store_achievements enable row level security;
drop policy if exists "Alpha Store achievements read own" on public.alpha_store_achievements;
create policy "Alpha Store achievements read own" on public.alpha_store_achievements
  for select to authenticated using ((select auth.uid()) = user_id);
drop policy if exists "Alpha Store achievements insert own" on public.alpha_store_achievements;
create policy "Alpha Store achievements insert own" on public.alpha_store_achievements
  for insert to authenticated with check ((select auth.uid()) = user_id);
drop policy if exists "Alpha Store achievements update own" on public.alpha_store_achievements;
create policy "Alpha Store achievements update own" on public.alpha_store_achievements
  for update to authenticated using ((select auth.uid()) = user_id)
  with check ((select auth.uid()) = user_id);
grant select, insert, update on public.alpha_store_achievements to authenticated;
commit;
