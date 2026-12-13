begin;

-- Store rank purchases must grant the matching community rank to the account
-- that made the purchase. The trigger runs inside the existing purchase
-- transaction, so an unmapped rank fails the purchase instead of charging
-- the account without granting the rank.
create or replace function private.alpha_store_grant_purchased_rank()
returns trigger
language plpgsql
security definer
set search_path = ''
as $function$
declare
  v_rank_key text;
begin
  if new.purchase_type <> 'purchase' or lower(coalesce(new.category, '')) <> 'ranks' or new.refunded then
    return new;
  end if;

  select cr.rank_key
    into v_rank_key
  from public.community_ranks cr
  where lower(cr.rank_key) = lower(coalesce(new.item_id, ''))
     or lower(cr.rank_name) = lower(coalesce(new.item_name, ''))
     or lower(regexp_replace(cr.rank_name, '[^a-zA-Z0-9]+', '-', 'g')) = lower(coalesce(new.item_id, ''))
  order by cr.sort_order desc
  limit 1;

  if v_rank_key is null then
    raise exception 'Store rank item "%" does not match a community rank. Purchase cancelled.', new.item_name;
  end if;

  -- Founder is reserved for the Founder account and cannot be purchased.
  if lower(v_rank_key) = 'founder' then
    raise exception 'Founder rank cannot be purchased. Purchase cancelled.';
  end if;

  insert into public.profile_ranks (profile_id, rank_key, assigned_by)
  values (new.buyer_id, v_rank_key, new.buyer_id)
  on conflict (profile_id, rank_key) do nothing;

  -- Keep the profile's primary rank consistent with the highest rank held.
  update public.profiles p
  set rank_key = (
    select cr.rank_key
    from public.profile_ranks pr
    join public.community_ranks cr on cr.rank_key = pr.rank_key
    where pr.profile_id = new.buyer_id
    order by cr.sort_order desc
    limit 1
  ),
  is_founder = false
  where p.id = new.buyer_id
    and coalesce(p.is_founder, false) = false;

  return new;
end;
$function$;

drop trigger if exists alpha_store_grant_purchased_rank on private.alpha_store_purchases;
create trigger alpha_store_grant_purchased_rank
after insert on private.alpha_store_purchases
for each row
execute function private.alpha_store_grant_purchased_rank();

commit;
