begin;

-- Keep a record only when the Store itself created the profile_ranks row.
-- This allows refunds to remove Store-granted ranks without deleting ranks
-- that were already assigned manually.
create table if not exists private.alpha_store_rank_grants (
  purchase_id uuid primary key
    references private.alpha_store_purchases(id) on delete cascade,
  profile_id uuid not null
    references auth.users(id) on delete cascade,
  rank_key text not null
    references public.community_ranks(rank_key),
  created_at timestamptz not null default now()
);

revoke all on private.alpha_store_rank_grants from public, anon, authenticated;

create or replace function private.alpha_store_grant_purchased_rank()
returns trigger
language plpgsql
security definer
set search_path = ''
as $function$
declare
  v_rank_key text;
  v_inserted_rows integer;
begin
  if new.purchase_type <> 'purchase'
     or lower(coalesce(new.category, '')) <> 'ranks'
     or new.refunded then
    return new;
  end if;

  -- These are the Store product IDs and their exact Alpha community ranks.
  v_rank_key := case lower(coalesce(new.item_id, ''))
    when 'rank_vip' then 'scout'
    when 'rank_mvp' then 'rogue'
    when 'rank_elite' then 'elite'
    when 'rank_legend' then 'alpha'
    when 'rank_alphaplus' then 'alpha_plus'
    else null
  end;

  if v_rank_key is null then
    raise exception 'Store rank product "%" has no configured community-rank mapping. Purchase cancelled.', new.item_id;
  end if;

  if v_rank_key = 'founder' then
    raise exception 'Founder rank cannot be purchased. Purchase cancelled.';
  end if;

  if not exists (
    select 1
    from public.community_ranks cr
    where cr.rank_key = v_rank_key
  ) then
    raise exception 'Community rank "%" is not configured. Purchase cancelled.', v_rank_key;
  end if;

  insert into public.profile_ranks (profile_id, rank_key, assigned_by)
  values (new.buyer_id, v_rank_key, new.buyer_id)
  on conflict (profile_id, rank_key) do nothing;

  get diagnostics v_inserted_rows = row_count;

  -- Record Store ownership only if this purchase created the rank row, or
  -- if an earlier Store purchase already owns that same rank assignment.
  if v_inserted_rows = 1
     or exists (
       select 1
       from private.alpha_store_rank_grants g
       where g.profile_id = new.buyer_id
         and g.rank_key = v_rank_key
     ) then
    insert into private.alpha_store_rank_grants (purchase_id, profile_id, rank_key)
    values (new.id, new.buyer_id, v_rank_key)
    on conflict (purchase_id) do nothing;
  end if;

  -- Lower sort_order is the higher Alpha rank. Founder remains untouched.
  update public.profiles p
  set rank_key = coalesce((
    select cr.rank_key
    from public.profile_ranks pr
    join public.community_ranks cr on cr.rank_key = pr.rank_key
    where pr.profile_id = new.buyer_id
    order by cr.sort_order asc
    limit 1
  ), 'member')
  where p.id = new.buyer_id
    and coalesce(p.is_founder, false) = false
    and p.rank_key <> 'founder';

  return new;
end;
$function$;

create or replace function private.alpha_store_revoke_refunded_rank()
returns trigger
language plpgsql
security definer
set search_path = ''
as $function$
declare
  v_profile_id uuid;
  v_rank_key text;
begin
  if old.refunded or not new.refunded then
    return new;
  end if;

  delete from private.alpha_store_rank_grants g
  where g.purchase_id = new.id
  returning g.profile_id, g.rank_key
  into v_profile_id, v_rank_key;

  if v_profile_id is null or v_rank_key is null then
    -- No Store grant record means the rank was not created by this purchase.
    return new;
  end if;

  -- Keep the rank while another non-refunded Store purchase still grants it.
  if not exists (
    select 1
    from private.alpha_store_rank_grants g
    join private.alpha_store_purchases p on p.id = g.purchase_id
    where g.profile_id = v_profile_id
      and g.rank_key = v_rank_key
      and p.refunded = false
  ) then
    delete from public.profile_ranks
    where profile_id = v_profile_id
      and rank_key = v_rank_key;

    -- Recalculate the account's primary rank without changing Founder status.
    update public.profiles p
    set rank_key = coalesce((
      select cr.rank_key
      from public.profile_ranks pr
      join public.community_ranks cr on cr.rank_key = pr.rank_key
      where pr.profile_id = v_profile_id
      order by cr.sort_order asc
      limit 1
    ), 'member')
    where p.id = v_profile_id
      and coalesce(p.is_founder, false) = false
      and p.rank_key <> 'founder';
  end if;

  return new;
end;
$function$;

drop trigger if exists alpha_store_grant_purchased_rank on private.alpha_store_purchases;
create trigger alpha_store_grant_purchased_rank
after insert on private.alpha_store_purchases
for each row
execute function private.alpha_store_grant_purchased_rank();

drop trigger if exists alpha_store_revoke_refunded_rank on private.alpha_store_purchases;
create trigger alpha_store_revoke_refunded_rank
after update of refunded on private.alpha_store_purchases
for each row
when (old.refunded is distinct from new.refunded)
execute function private.alpha_store_revoke_refunded_rank();

commit;
