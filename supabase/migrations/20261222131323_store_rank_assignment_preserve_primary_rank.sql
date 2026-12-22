begin;

-- Store purchases and refunds must affect only the multi-rank assignment table.
-- The primary community profile rank is managed independently and must not be
-- rewritten by Store transactions.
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

  -- Do not mark an already-existing manual rank as Store-owned.
  -- If another Store purchase already owns this rank, track this purchase too.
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
    return new;
  end if;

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
  end if;

  return new;
end;
$function$;

commit;
