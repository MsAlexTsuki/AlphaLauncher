-- Award 20 account-bound Alpha Level XP for every item acquired through a Store purchase.
-- Bundles award XP per newly acquired component; gifts and mystery boxes count as purchased items
-- for the buyer. Redeemed/admin-granted items are not purchases.

alter table public.alpha_level_xp_awards
  drop constraint if exists alpha_level_xp_awards_source_check;

alter table public.alpha_level_xp_awards
  add constraint alpha_level_xp_awards_source_check
  check (source = any (array[
    'PLAYTIME'::text,
    'MINING'::text,
    'CHALLENGE'::text,
    'ADMIN_ADJUSTMENT'::text,
    'STORE_PURCHASE'::text
  ]));

create or replace function private.alpha_level_award_store_purchase_xp()
returns trigger
language plpgsql
security definer
set search_path = ''
as $function$
declare
  v_item_id text;
  v_inserted integer := 0;
  v_item_ids jsonb;
begin
  if new.refunded is true
     or new.purchase_type not in ('purchase', 'gift', 'box') then
    return new;
  end if;

  v_item_ids := case
    when jsonb_typeof(new.metadata->'purchased_item_ids') = 'array'
      then new.metadata->'purchased_item_ids'
    else jsonb_build_array(new.item_id)
  end;

  for v_item_id in
    select distinct btrim(item.value)
    from jsonb_array_elements_text(v_item_ids) as item(value)
    where item.value is not null and btrim(item.value) <> ''
  loop
    insert into public.alpha_level_xp_awards(
      user_id, award_id, source, amount, description
    )
    values (
      new.buyer_id,
      'store-purchase:' || new.id::text || ':' || md5(v_item_id),
      'STORE_PURCHASE',
      20,
      'Alpha Store purchase: ' || v_item_id
    )
    on conflict (user_id, award_id) do nothing;

    get diagnostics v_inserted = row_count;

    if v_inserted > 0 then
      insert into public.alpha_level_profiles(user_id, total_xp)
      values (new.buyer_id, 20)
      on conflict (user_id) do update
        set total_xp = public.alpha_level_profiles.total_xp + excluded.total_xp,
            updated_at = now();
    end if;
  end loop;

  return new;
end;
$function$;

revoke all on function private.alpha_level_award_store_purchase_xp()
  from public, anon, authenticated, service_role;

drop trigger if exists alpha_store_purchase_awards_alpha_level_xp
  on private.alpha_store_purchases;

create trigger alpha_store_purchase_awards_alpha_level_xp
after insert on private.alpha_store_purchases
for each row
execute function private.alpha_level_award_store_purchase_xp();
