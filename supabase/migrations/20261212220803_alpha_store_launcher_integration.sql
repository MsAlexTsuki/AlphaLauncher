-- Alpha Store RPC backend and Cape Vault Launcher integration.
-- Includes the deployed server-side Store command router and Founder-gated Cape Vault.
begin;
create schema if not exists private;

create table if not exists private.alpha_store_bank_ledger (
  id uuid default gen_random_uuid() not null,
  by_name text default ''::text not null,
  reason text not null,
  amount bigint not null,
  total bigint not null,
  recipients text[] default '{}'::text[] not null,
  mode text default 'payout'::text not null,
  created_at timestamp with time zone default now() not null
);

create table if not exists private.alpha_store_code_claims (
  code text not null,
  user_id uuid not null,
  claimed_at timestamp with time zone default now() not null
);

create table if not exists private.alpha_store_codes (
  code text not null,
  reward_type text not null,
  reward_value jsonb not null,
  max_uses integer not null,
  used_count integer default 0 not null,
  created_at timestamp with time zone default now() not null,
  updated_at timestamp with time zone default now() not null
);

create table if not exists private.alpha_store_config (
  singleton boolean default true not null,
  config jsonb not null,
  updated_at timestamp with time zone default now() not null,
  updated_by uuid
);

create table if not exists private.alpha_store_daily_box_claims (
  user_id uuid not null,
  claim_date date not null,
  prize_type text not null,
  prize_value text not null,
  created_at timestamp with time zone default now() not null
);

create table if not exists private.alpha_store_freezes (
  user_id uuid not null,
  reason text not null,
  until_at timestamp with time zone,
  created_by uuid,
  created_at timestamp with time zone default now() not null
);

create table if not exists private.alpha_store_integrations (
  singleton boolean default true not null,
  big_threshold bigint default 5000 not null,
  notifications jsonb default '{"big": true, "sold": false, "payout": true, "refund": false, "publish": true}'::jsonb not null,
  updated_at timestamp with time zone default now() not null,
  updated_by uuid
);

create table if not exists private.alpha_store_logs (
  id uuid default gen_random_uuid() not null,
  user_id uuid,
  by_name text default ''::text not null,
  body text not null,
  created_at timestamp with time zone default now() not null
);

create table if not exists private.alpha_store_mod_state (
  singleton boolean default true not null,
  state jsonb default '{}'::jsonb not null,
  updated_at timestamp with time zone default now() not null,
  updated_by uuid
);

create table if not exists private.alpha_store_notifications (
  id uuid default gen_random_uuid() not null,
  user_id uuid not null,
  notification_type text not null,
  title text not null,
  body text default ''::text not null,
  read_at timestamp with time zone,
  created_at timestamp with time zone default now() not null
);

create table if not exists private.alpha_store_player_state (
  user_id uuid not null,
  streak integer default 0 not null,
  last_daily_claim date,
  start_claimed boolean default false not null,
  updated_at timestamp with time zone default now() not null
);

create table if not exists private.alpha_store_purchases (
  id uuid default gen_random_uuid() not null,
  buyer_id uuid not null,
  recipient_id uuid,
  item_id text not null,
  item_name text not null,
  category text default 'shop'::text not null,
  price bigint not null,
  purchase_type text default 'purchase'::text not null,
  metadata jsonb default '{}'::jsonb not null,
  refunded boolean default false not null,
  created_at timestamp with time zone default now() not null,
  refunded_at timestamp with time zone
);

create table if not exists private.alpha_store_staff (
  user_id uuid not null,
  role text not null,
  permissions text[] default '{}'::text[] not null,
  created_at timestamp with time zone default now() not null,
  updated_at timestamp with time zone default now() not null,
  updated_by uuid
);

create table if not exists private.alpha_store_support_tickets (
  id text default ('T-'::text || upper(substr(replace((gen_random_uuid())::text, '-'::text, ''::text), 1, 10))) not null,
  user_id uuid not null,
  player text not null,
  category text not null,
  item text default ''::text not null,
  item_id text default ''::text not null,
  body text not null,
  status text default 'open'::text not null,
  case_ref text default ''::text not null,
  done_at timestamp with time zone,
  updated_by text default ''::text not null,
  created_at timestamp with time zone default now() not null,
  updated_at timestamp with time zone default now() not null
);

create table if not exists private.alpha_store_team_data (
  singleton boolean default true not null,
  data jsonb default '{"train": {}, "shifts": [], "approvals": []}'::jsonb not null,
  updated_at timestamp with time zone default now() not null,
  updated_by uuid
);

create table if not exists private.alpha_store_versions (
  id uuid default gen_random_uuid() not null,
  version integer not null,
  config jsonb not null,
  created_by uuid,
  created_at timestamp with time zone default now() not null
);

create table if not exists public.capes (
  id text not null,
  name text not null,
  collection text default ''::text not null,
  rank text default 'Unassigned'::text not null,
  status text default 'Concept'::text not null,
  tags jsonb default '[]'::jsonb not null,
  notes text default ''::text not null,
  asset_path text not null,
  store_item_id text,
  w integer,
  h integer,
  added timestamp with time zone default now() not null,
  created_by uuid
);

create table if not exists public.user_capes (
  user_id uuid not null,
  cape_id text not null,
  fav boolean default false not null,
  owned boolean default false not null
);

do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_bank_ledger_mode_check') then
    alter table private.alpha_store_bank_ledger add constraint alpha_store_bank_ledger_mode_check CHECK ((mode = ANY (ARRAY['payout'::text, 'refund'::text])));
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_bank_ledger_pkey') then
    alter table private.alpha_store_bank_ledger add constraint alpha_store_bank_ledger_pkey PRIMARY KEY (id);
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_bank_ledger_total_check') then
    alter table private.alpha_store_bank_ledger add constraint alpha_store_bank_ledger_total_check CHECK ((total >= 0));
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_code_claims_code_fkey') then
    alter table private.alpha_store_code_claims add constraint alpha_store_code_claims_code_fkey FOREIGN KEY (code) REFERENCES private.alpha_store_codes(code) ON DELETE CASCADE;
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_code_claims_pkey') then
    alter table private.alpha_store_code_claims add constraint alpha_store_code_claims_pkey PRIMARY KEY (code, user_id);
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_code_claims_user_id_fkey') then
    alter table private.alpha_store_code_claims add constraint alpha_store_code_claims_user_id_fkey FOREIGN KEY (user_id) REFERENCES auth.users(id) ON DELETE CASCADE;
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_codes_max_uses_check') then
    alter table private.alpha_store_codes add constraint alpha_store_codes_max_uses_check CHECK ((max_uses > 0));
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_codes_pkey') then
    alter table private.alpha_store_codes add constraint alpha_store_codes_pkey PRIMARY KEY (code);
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_codes_reward_type_check') then
    alter table private.alpha_store_codes add constraint alpha_store_codes_reward_type_check CHECK ((reward_type = ANY (ARRAY['coins'::text, 'item'::text])));
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_codes_used_count_check') then
    alter table private.alpha_store_codes add constraint alpha_store_codes_used_count_check CHECK ((used_count >= 0));
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_config_pkey') then
    alter table private.alpha_store_config add constraint alpha_store_config_pkey PRIMARY KEY (singleton);
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_config_singleton_check') then
    alter table private.alpha_store_config add constraint alpha_store_config_singleton_check CHECK ((singleton IS TRUE));
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_config_updated_by_fkey') then
    alter table private.alpha_store_config add constraint alpha_store_config_updated_by_fkey FOREIGN KEY (updated_by) REFERENCES auth.users(id) ON DELETE SET NULL;
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_daily_box_claims_pkey') then
    alter table private.alpha_store_daily_box_claims add constraint alpha_store_daily_box_claims_pkey PRIMARY KEY (user_id, claim_date);
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_daily_box_claims_prize_type_check') then
    alter table private.alpha_store_daily_box_claims add constraint alpha_store_daily_box_claims_prize_type_check CHECK ((prize_type = ANY (ARRAY['coins'::text, 'item'::text])));
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_daily_box_claims_user_id_fkey') then
    alter table private.alpha_store_daily_box_claims add constraint alpha_store_daily_box_claims_user_id_fkey FOREIGN KEY (user_id) REFERENCES auth.users(id) ON DELETE CASCADE;
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_freezes_created_by_fkey') then
    alter table private.alpha_store_freezes add constraint alpha_store_freezes_created_by_fkey FOREIGN KEY (created_by) REFERENCES auth.users(id) ON DELETE SET NULL;
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_freezes_pkey') then
    alter table private.alpha_store_freezes add constraint alpha_store_freezes_pkey PRIMARY KEY (user_id);
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_freezes_user_id_fkey') then
    alter table private.alpha_store_freezes add constraint alpha_store_freezes_user_id_fkey FOREIGN KEY (user_id) REFERENCES auth.users(id) ON DELETE CASCADE;
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_integrations_big_threshold_check') then
    alter table private.alpha_store_integrations add constraint alpha_store_integrations_big_threshold_check CHECK ((big_threshold > 0));
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_integrations_pkey') then
    alter table private.alpha_store_integrations add constraint alpha_store_integrations_pkey PRIMARY KEY (singleton);
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_integrations_singleton_check') then
    alter table private.alpha_store_integrations add constraint alpha_store_integrations_singleton_check CHECK ((singleton IS TRUE));
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_integrations_updated_by_fkey') then
    alter table private.alpha_store_integrations add constraint alpha_store_integrations_updated_by_fkey FOREIGN KEY (updated_by) REFERENCES auth.users(id) ON DELETE SET NULL;
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_logs_pkey') then
    alter table private.alpha_store_logs add constraint alpha_store_logs_pkey PRIMARY KEY (id);
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_logs_user_id_fkey') then
    alter table private.alpha_store_logs add constraint alpha_store_logs_user_id_fkey FOREIGN KEY (user_id) REFERENCES auth.users(id) ON DELETE SET NULL;
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_mod_state_pkey') then
    alter table private.alpha_store_mod_state add constraint alpha_store_mod_state_pkey PRIMARY KEY (singleton);
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_mod_state_singleton_check') then
    alter table private.alpha_store_mod_state add constraint alpha_store_mod_state_singleton_check CHECK ((singleton IS TRUE));
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_mod_state_updated_by_fkey') then
    alter table private.alpha_store_mod_state add constraint alpha_store_mod_state_updated_by_fkey FOREIGN KEY (updated_by) REFERENCES auth.users(id) ON DELETE SET NULL;
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_notifications_pkey') then
    alter table private.alpha_store_notifications add constraint alpha_store_notifications_pkey PRIMARY KEY (id);
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_notifications_user_id_fkey') then
    alter table private.alpha_store_notifications add constraint alpha_store_notifications_user_id_fkey FOREIGN KEY (user_id) REFERENCES auth.users(id) ON DELETE CASCADE;
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_player_state_pkey') then
    alter table private.alpha_store_player_state add constraint alpha_store_player_state_pkey PRIMARY KEY (user_id);
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_player_state_streak_check') then
    alter table private.alpha_store_player_state add constraint alpha_store_player_state_streak_check CHECK ((streak >= 0));
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_player_state_user_id_fkey') then
    alter table private.alpha_store_player_state add constraint alpha_store_player_state_user_id_fkey FOREIGN KEY (user_id) REFERENCES auth.users(id) ON DELETE CASCADE;
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_purchases_buyer_id_fkey') then
    alter table private.alpha_store_purchases add constraint alpha_store_purchases_buyer_id_fkey FOREIGN KEY (buyer_id) REFERENCES auth.users(id) ON DELETE RESTRICT;
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_purchases_pkey') then
    alter table private.alpha_store_purchases add constraint alpha_store_purchases_pkey PRIMARY KEY (id);
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_purchases_price_check') then
    alter table private.alpha_store_purchases add constraint alpha_store_purchases_price_check CHECK ((price >= 0));
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_purchases_purchase_type_check') then
    alter table private.alpha_store_purchases add constraint alpha_store_purchases_purchase_type_check CHECK ((purchase_type = ANY (ARRAY['purchase'::text, 'gift'::text, 'box'::text])));
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_purchases_recipient_id_fkey') then
    alter table private.alpha_store_purchases add constraint alpha_store_purchases_recipient_id_fkey FOREIGN KEY (recipient_id) REFERENCES auth.users(id) ON DELETE SET NULL;
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_staff_pkey') then
    alter table private.alpha_store_staff add constraint alpha_store_staff_pkey PRIMARY KEY (user_id);
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_staff_role_check') then
    alter table private.alpha_store_staff add constraint alpha_store_staff_role_check CHECK ((role = ANY (ARRAY['trial_moderator'::text, 'moderator'::text, 'senior_moderator'::text, 'admin'::text, 'senior_admin'::text, 'platform_admin'::text, 'manager'::text, 'developer'::text, 'owner'::text, 'custom'::text])));
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_staff_updated_by_fkey') then
    alter table private.alpha_store_staff add constraint alpha_store_staff_updated_by_fkey FOREIGN KEY (updated_by) REFERENCES auth.users(id) ON DELETE SET NULL;
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_staff_user_id_fkey') then
    alter table private.alpha_store_staff add constraint alpha_store_staff_user_id_fkey FOREIGN KEY (user_id) REFERENCES auth.users(id) ON DELETE CASCADE;
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_support_tickets_pkey') then
    alter table private.alpha_store_support_tickets add constraint alpha_store_support_tickets_pkey PRIMARY KEY (id);
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_support_tickets_user_id_fkey') then
    alter table private.alpha_store_support_tickets add constraint alpha_store_support_tickets_user_id_fkey FOREIGN KEY (user_id) REFERENCES auth.users(id) ON DELETE CASCADE;
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_team_data_pkey') then
    alter table private.alpha_store_team_data add constraint alpha_store_team_data_pkey PRIMARY KEY (singleton);
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_team_data_singleton_check') then
    alter table private.alpha_store_team_data add constraint alpha_store_team_data_singleton_check CHECK ((singleton IS TRUE));
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_team_data_updated_by_fkey') then
    alter table private.alpha_store_team_data add constraint alpha_store_team_data_updated_by_fkey FOREIGN KEY (updated_by) REFERENCES auth.users(id) ON DELETE SET NULL;
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_versions_created_by_fkey') then
    alter table private.alpha_store_versions add constraint alpha_store_versions_created_by_fkey FOREIGN KEY (created_by) REFERENCES auth.users(id) ON DELETE SET NULL;
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='alpha_store_versions_pkey') then
    alter table private.alpha_store_versions add constraint alpha_store_versions_pkey PRIMARY KEY (id);
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='capes_created_by_fkey') then
    alter table public.capes add constraint capes_created_by_fkey FOREIGN KEY (created_by) REFERENCES auth.users(id) ON DELETE SET NULL;
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='capes_pkey') then
    alter table public.capes add constraint capes_pkey PRIMARY KEY (id);
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='user_capes_cape_id_fkey') then
    alter table public.user_capes add constraint user_capes_cape_id_fkey FOREIGN KEY (cape_id) REFERENCES capes(id) ON DELETE CASCADE;
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='user_capes_pkey') then
    alter table public.user_capes add constraint user_capes_pkey PRIMARY KEY (user_id, cape_id);
  end if;
end $migration$;
do $migration$ begin
  if not exists (select 1 from pg_constraint where conname='user_capes_user_id_fkey') then
    alter table public.user_capes add constraint user_capes_user_id_fkey FOREIGN KEY (user_id) REFERENCES auth.users(id) ON DELETE CASCADE;
  end if;
end $migration$;

CREATE INDEX IF NOT EXISTS alpha_store_bank_ledger_created_idx ON private.alpha_store_bank_ledger USING btree (created_at DESC);
CREATE INDEX IF NOT EXISTS alpha_store_logs_created_idx ON private.alpha_store_logs USING btree (created_at DESC);
CREATE INDEX IF NOT EXISTS alpha_store_notifications_user_created_idx ON private.alpha_store_notifications USING btree (user_id, created_at DESC);
CREATE INDEX IF NOT EXISTS alpha_store_purchases_buyer_created_idx ON private.alpha_store_purchases USING btree (buyer_id, created_at DESC);
CREATE INDEX IF NOT EXISTS alpha_store_purchases_item_idx ON private.alpha_store_purchases USING btree (item_id, created_at DESC);
CREATE INDEX IF NOT EXISTS alpha_store_purchases_recipient_created_idx ON private.alpha_store_purchases USING btree (recipient_id, created_at DESC);
CREATE INDEX IF NOT EXISTS alpha_store_support_tickets_created_idx ON private.alpha_store_support_tickets USING btree (created_at DESC);
CREATE INDEX IF NOT EXISTS alpha_store_versions_created_idx ON private.alpha_store_versions USING btree (created_at DESC);
CREATE UNIQUE INDEX IF NOT EXISTS capes_store_item_id_unique ON public.capes USING btree (store_item_id) WHERE ((store_item_id IS NOT NULL) AND (length(btrim(store_item_id)) > 0));

CREATE OR REPLACE FUNCTION private.alpha_store_change_balance(p_account_id uuid, p_signed_amount bigint, p_reference text, p_description text, p_item_id text DEFAULT NULL::text)
 RETURNS bigint
 LANGUAGE plpgsql
 SECURITY DEFINER
 SET search_path TO ''
AS $function$
declare
  v_balance bigint; v_next bigint; v_type text; v_existing private.alpha_coin_transactions%rowtype;
begin
  if p_account_id is null then raise exception 'Alpha Account is required.'; end if;
  if p_signed_amount = 0 then
    select w.balance into v_balance from private.alpha_coin_wallets w where w.account_id = p_account_id;
    return coalesce(v_balance, 0);
  end if;
  if p_reference is null or length(btrim(p_reference)) not between 1 and 160 then raise exception 'A valid transaction reference is required.'; end if;
  if length(coalesce(p_description, '')) > 200 then raise exception 'Transaction description is too long.'; end if;
  v_type := case when p_signed_amount > 0 then 'credit' else 'debit' end;
  insert into private.alpha_coin_wallets (account_id) values (p_account_id) on conflict (account_id) do nothing;
  select w.balance into v_balance from private.alpha_coin_wallets w where w.account_id = p_account_id for update;
  select t.* into v_existing from private.alpha_coin_transactions t
    where t.account_id = p_account_id and t.transaction_type = v_type and t.reference_id = p_reference
    order by t.created_at desc limit 1;
  if found then
    if v_existing.amount <> p_signed_amount or v_existing.description <> coalesce(p_description, '') then
      raise exception 'Transaction reference was already used for a different operation.';
    end if;
    return v_balance;
  end if;
  if p_signed_amount < 0 and v_balance < -p_signed_amount then raise exception 'Insufficient AlphaCoins balance.'; end if;
  v_next := v_balance + p_signed_amount;
  if v_next < 0 or (p_signed_amount > 0 and v_next < v_balance) then raise exception 'AlphaCoins balance is outside the supported range.'; end if;
  insert into private.alpha_coin_transactions (account_id, transaction_type, amount, balance_after, reference_id, item_id, description, created_by)
  values (p_account_id, v_type, p_signed_amount, v_next, p_reference, p_item_id, coalesce(p_description, ''), auth.uid());
  update private.alpha_coin_wallets set balance = v_next, updated_at = now() where account_id = p_account_id;
  return v_next;
end;
$function$;

CREATE OR REPLACE FUNCTION private.alpha_store_has_permission(p_user_id uuid, p_permission text)
 RETURNS boolean
 LANGUAGE sql
 STABLE SECURITY DEFINER
 SET search_path TO ''
AS $function$
  select private.alpha_store_is_founder(p_user_id)
  or exists (
    select 1 from private.alpha_store_staff s
    where s.user_id=p_user_id
      and p_permission = any(
        case when cardinality(s.permissions)>0 then s.permissions else private.alpha_store_role_groups(s.role) end
      )
  );
$function$;

CREATE OR REPLACE FUNCTION private.alpha_store_is_founder(p_user_id uuid)
 RETURNS boolean
 LANGUAGE sql
 STABLE SECURITY DEFINER
 SET search_path TO ''
AS $function$
  select coalesce((select p.is_founder is true from public.profiles p where p.id = p_user_id), false)
  or exists (select 1 from public.profile_ranks r where r.profile_id = p_user_id and lower(r.rank_key) = 'founder');
$function$;

CREATE OR REPLACE FUNCTION private.alpha_store_item_price(p_config jsonb, p_item_id text)
 RETURNS bigint
 LANGUAGE plpgsql
 STABLE SECURITY DEFINER
 SET search_path TO ''
AS $function$
declare
  v_item jsonb;
  v_daily jsonb := coalesce(p_config->'daily', '{}'::jsonb);
  v_sale numeric := 0;
  v_event jsonb;
  v_price bigint;
  v_stock integer;
  v_sold bigint;
begin
  select e.value into v_item
  from jsonb_array_elements(coalesce(p_config->'items','[]'::jsonb)) e(value)
  where e.value->>'id' = p_item_id
  limit 1;
  if v_item is null then return -1; end if;
  if coalesce((v_item->>'hidden')::boolean,false) then return -1; end if;
  if nullif(v_item->>'from','') is not null and (v_item->>'from')::timestamptz > now() then return -1; end if;
  if nullif(v_item->>'until','') is not null and (v_item->>'until')::timestamptz <= now() then return -1; end if;

  v_sale := greatest(0, least(90, coalesce(nullif(v_item->>'sale','')::numeric,0)));
  if nullif(v_daily->>'saleEnd','') is not null and (v_daily->>'saleEnd')::timestamptz <= now() then
    v_sale := 0;
  end if;
  for v_event in select e.value from jsonb_array_elements(coalesce(v_daily->'events','[]'::jsonb)) e(value)
  loop
    if (nullif(v_event->>'start','') is null or (v_event->>'start')::timestamptz <= now())
       and (nullif(v_event->>'end','') is null or (v_event->>'end')::timestamptz >= now())
       and (coalesce(v_event->>'cat','all') = 'all' or v_event->>'cat' = v_item->>'cat') then
      v_sale := greatest(v_sale, least(90, greatest(0, coalesce(nullif(v_event->>'pct','')::numeric,0))));
    end if;
  end loop;

  v_price := greatest(0, round(coalesce(nullif(v_item->>'price','')::numeric,0) * (100-v_sale) / 100)::bigint);
  v_stock := coalesce(nullif(v_item->>'stock','')::integer,0);
  if v_stock > 0 then
    select count(*) into v_sold
    from private.alpha_store_purchases p
    where p.refunded is false and (p.item_id = p_item_id or p.metadata->'purchased_item_ids' @> jsonb_build_array(p_item_id));
    if v_sold >= v_stock then return -1; end if;
  end if;
  return v_price;
end;
$function$;

CREATE OR REPLACE FUNCTION private.alpha_store_rank_limit(p_config jsonb, p_role text, p_kind text)
 RETURNS bigint
 LANGUAGE plpgsql
 STABLE SECURITY DEFINER
 SET search_path TO ''
AS $function$
declare v_override text; v_default bigint;
begin
  v_override := p_config->'daily'->'rankCaps'->p_role->>p_kind;
  if v_override is not null then return greatest(0,v_override::bigint); end if;
  v_default := case p_role
    when 'trial_moderator' then 0
    when 'moderator' then case when p_kind='give' then 0 else 1000 end
    when 'senior_moderator' then case when p_kind='give' then 1000 else 5000 end
    when 'admin' then case when p_kind='give' then 5000 else 20000 end
    when 'senior_admin' then case when p_kind='give' then 20000 else 100000 end
    when 'platform_admin' then case when p_kind='give' then 50000 else 250000 end
    when 'manager' then case when p_kind='give' then 100000 else null end
    when 'developer' then 0
    else null
  end;
  return v_default;
end;
$function$;

CREATE OR REPLACE FUNCTION private.alpha_store_require_action(p_user_id uuid, p_groups text[], p_tabs text[])
 RETURNS void
 LANGUAGE plpgsql
 SECURITY DEFINER
 SET search_path TO ''
AS $function$
declare v_role text; v_permissions text[];
begin
  if p_user_id is null then raise exception 'Authentication required.' using errcode='42501'; end if;
  if private.alpha_store_is_founder(p_user_id) then return; end if;
  select s.role,case when cardinality(s.permissions)>0 then s.permissions else private.alpha_store_role_groups(s.role) end
    into v_role,v_permissions
  from private.alpha_store_staff s where s.user_id=p_user_id;
  if v_role is null then raise exception 'You do not have Store staff access.' using errcode='42501'; end if;
  if not exists(select 1 from unnest(coalesce(p_groups,'{}'::text[])) g where g=any(coalesce(v_permissions,'{}'::text[]))) then
    raise exception 'Your Store rank does not have permission for this section.' using errcode='42501';
  end if;
  if cardinality(coalesce(p_tabs,'{}'::text[]))>0
     and not exists(select 1 from unnest(p_tabs) t where private.alpha_store_role_can_tab(v_role,t)) then
    raise exception 'Your Store rank cannot access this administration page.' using errcode='42501';
  end if;
end;
$function$;

CREATE OR REPLACE FUNCTION private.alpha_store_require_permission(p_user_id uuid, p_permission text)
 RETURNS void
 LANGUAGE plpgsql
 SECURITY DEFINER
 SET search_path TO ''
AS $function$
begin
  if p_user_id is null then raise exception 'Authentication required.' using errcode = '42501'; end if;
  if private.alpha_store_is_founder(p_user_id) then return; end if;
  if p_permission = 'admin' and exists (select 1 from private.alpha_store_staff s where s.user_id = p_user_id) then return; end if;
  if private.alpha_store_has_permission(p_user_id, p_permission) then return; end if;
  raise exception 'You do not have permission to perform this Store action.' using errcode = '42501';
end;
$function$;

CREATE OR REPLACE FUNCTION private.alpha_store_role_can_tab(p_role text, p_tab text)
 RETURNS boolean
 LANGUAGE sql
 IMMUTABLE SECURITY DEFINER
 SET search_path TO ''
AS $function$
  select case p_role
    when 'trial_moderator' then p_tab = any(array['dash','mod','customers','history','log','inbox','train','shift','approvals','news','schedule','kb','dcheck','dir','leave']::text[])
    when 'moderator' then p_tab = any(array['dash','mod','customers','history','log','stats','calendar','inbox','train','shift','approvals','news','schedule','kb','dcheck','dir','leave']::text[])
    when 'senior_moderator' then p_tab = any(array['dash','mod','customers','history','log','stats','insights','calendar','players','inbox','train','shift','approvals','team','news','schedule','kb','dcheck','dir','leave','quality','sstats']::text[])
    when 'admin' then not (p_tab = any(array['economy','goals','reviews','access','releases','promo','bugs']::text[]))
    when 'senior_admin' then not (p_tab = any(array['goals','reviews','access','releases','promo','bugs']::text[]))
    when 'platform_admin' then not (p_tab = any(array['staff','goals','reviews','access','promo']::text[]))
    when 'manager' then p_tab <> 'bank'
    when 'developer' then not (p_tab = any(array['mod','players','economy','bank','customers','inbox','goals','reviews','access','promo','quality','sstats']::text[]))
    when 'owner' then true
    when 'founder' then true
    when 'custom' then true
    else false
  end;
$function$;

CREATE OR REPLACE FUNCTION private.alpha_store_role_groups(p_role text)
 RETURNS text[]
 LANGUAGE sql
 IMMUTABLE SECURITY DEFINER
 SET search_path TO ''
AS $function$
  select case p_role
    when 'trial_moderator' then array['overview','players']::text[]
    when 'moderator' then array['overview','players']::text[]
    when 'senior_moderator' then array['overview','players']::text[]
    when 'admin' then array['overview','catalog','promotions','players']::text[]
    when 'senior_admin' then array['overview','catalog','promotions','players']::text[]
    when 'platform_admin' then array['overview','catalog','promotions','players','setup']::text[]
    when 'manager' then array['overview','catalog','promotions','players','setup']::text[]
    when 'developer' then array['overview','catalog','setup']::text[]
    when 'owner' then array['overview','catalog','promotions','players','bank','setup']::text[]
    when 'founder' then array['overview','catalog','promotions','players','bank','setup']::text[]
    else '{}'::text[]
  end;
$function$;

CREATE OR REPLACE FUNCTION public.alpha_store_command(p_command text, p_args jsonb DEFAULT '{}'::jsonb)
 RETURNS jsonb
 LANGUAGE plpgsql
 SECURITY DEFINER
 SET search_path TO ''
AS $function$
declare
  v_user uuid := auth.uid();
  v_args jsonb := coalesce(p_args, '{}'::jsonb);
  v_config jsonb;
  v_daily jsonb;
  v_profile_name text;
  v_target_name text;
  v_target uuid;
  v_role text;
  v_permissions text[];
  v_is_founder boolean;
  v_is_admin boolean;
  v_balance bigint;
  v_new_balance bigint;
  v_owned jsonb;
  v_equipped jsonb;
  v_gifts jsonb;
  v_result jsonb;
  v_id uuid;
  v_item_id text;
  v_item jsonb;
  v_bundle jsonb;
  v_box jsonb;
  v_reward jsonb;
  v_reward_days jsonb;
  v_components text[];
  v_remove_ids text[];
  v_price bigint;
  v_sale numeric;
  v_event jsonb;
  v_stock bigint;
  v_code text;
  v_code_json jsonb;
  v_code_row private.alpha_store_codes%rowtype;
  v_code_type text;
  v_code_value jsonb;
  v_code_max integer;
  v_amount bigint;
  v_streak integer;
  v_new_streak integer;
  v_last_claim date;
  v_claim_date date := current_date;
  v_reward_index integer;
  v_reward_coins bigint;
  v_reward_item text;
  v_prize_options jsonb := '[]'::jsonb;
  v_prize_entry jsonb;
  v_prize_type text;
  v_prize_value text;
  v_prizes jsonb;
  v_gift_items jsonb;
  v_gift_entry jsonb;
  v_message text;
  v_to text;
  v_title text;
  v_type text;
  v_recipient uuid;
  v_ticket_id text;
  v_purchase private.alpha_store_purchases%rowtype;
  v_refund bigint;
  v_refund_pct numeric;
  v_box_items text[];
  v_odds numeric[];
  v_weight numeric;
  v_total_weight numeric;
  v_roll numeric;
  v_rarity text;
  v_rarity_index integer;
  v_item_name text;
  v_category text;
  v_meta jsonb;
  v_ids text[];
  v_player_ids uuid[];
  v_names text[];
  v_collected bigint;
  v_distributed bigint;
  v_bank_balance bigint;
  v_big bigint;
  v_on jsonb;
  v_text text;
  v_status text;
  v_case text;
  v_done_at timestamptz;
  v_until timestamptz;
  v_member jsonb;
  v_perms text[];
  v_now timestamptz := now();
  v_integrations jsonb;
  v_sold_out jsonb;
begin
  if v_user is null then
    raise exception 'Sign in with your Alpha Account to use the Store.' using errcode = '42501';
  end if;

  select p.username into v_profile_name
  from public.profiles p where p.id = v_user;
  if v_profile_name is null then
    select split_part(u.email,'@',1) into v_profile_name from auth.users u where u.id = v_user;
  end if;
  v_profile_name := coalesce(v_profile_name, 'AlphaPlayer');

  insert into private.alpha_coin_wallets(account_id) values(v_user) on conflict(account_id) do nothing;
  select w.balance into v_balance from private.alpha_coin_wallets w where w.account_id=v_user;

  select c.config into v_config
  from private.alpha_store_config c where c.singleton is true;
  v_config := coalesce(v_config, '{}'::jsonb);
  v_daily := coalesce(v_config->'daily', '{}'::jsonb);

  v_is_founder := private.alpha_store_is_founder(v_user);
  select s.role, s.permissions into v_role, v_permissions
  from private.alpha_store_staff s where s.user_id = v_user;
  v_is_admin := v_is_founder or v_role is not null;
  v_permissions := case when v_is_founder then array['overview','catalog','promotions','players','bank','setup']::text[]
                        when v_role is not null and cardinality(coalesce(v_permissions,'{}'::text[]))=0 then private.alpha_store_role_groups(v_role)
                        else coalesce(v_permissions, '{}'::text[]) end;

  if left(p_command,6)='admin_' then
    case p_command
      when 'admin_list_versions' then perform private.alpha_store_require_action(v_user,array['setup'],array['versions']);
      when 'admin_list_staff' then perform private.alpha_store_require_action(v_user,array['setup'],array['staff','ranks']);
      when 'admin_save_staff','admin_remove_staff' then
        if not v_is_founder then raise exception 'Only the Founder can manage Store staff.' using errcode='42501'; end if;
      when 'admin_list_players' then perform private.alpha_store_require_action(v_user,array['players'],array['players','customers','economy','export','bank']);
      when 'admin_list_purchases' then perform private.alpha_store_require_action(v_user,array['players','overview','bank'],array['history','stats','insights','economy','export','audit','bank','customers','wreport','goals','inbox','mod']);
      when 'admin_give_coins','admin_give_item','admin_remove_item' then perform private.alpha_store_require_action(v_user,array['players'],array['players','customers']);
      when 'admin_refund' then perform private.alpha_store_require_action(v_user,array['players'],array['mod','history','customers']);
      when 'admin_list_codes' then perform private.alpha_store_require_action(v_user,array['promotions','players'],array['codes','export','audit','mod']);
      when 'admin_save_code' then perform private.alpha_store_require_action(v_user,array['promotions','players'],array['codes','audit','mod']);
      when 'admin_save_codes','admin_delete_code' then perform private.alpha_store_require_action(v_user,array['promotions'],array['codes','audit','export']);
      when 'admin_bank_state','admin_bank_payout' then perform private.alpha_store_require_action(v_user,array['bank'],array['bank']);
      when 'admin_list_logs' then perform private.alpha_store_require_action(v_user,array['overview','players'],array['log','mod','team','wreport','access']);
      when 'admin_log' then perform private.alpha_store_require_permission(v_user,'admin');
      when 'admin_get_mod_state','admin_save_mod_state','admin_freeze_player','admin_unfreeze_player' then
        perform private.alpha_store_require_action(v_user,array['players'],array['mod']);
      when 'admin_get_team_data','admin_save_team_data' then
        perform private.alpha_store_require_action(v_user,array['setup','players'],array['team']);
      when 'admin_list_support_tickets','admin_update_support_ticket','admin_send_reply' then
        perform private.alpha_store_require_action(v_user,array['players'],array['inbox','mod']);
      when 'admin_get_integrations','admin_save_integrations','admin_test_webhook' then
        perform private.alpha_store_require_action(v_user,array['setup'],array['integrations']);
      else
        raise exception 'Unknown or unsupported Store administration command: %', p_command using errcode='22023';
    end case;
  elsif p_command = 'save_store_config' then
    if not (private.alpha_store_has_permission(v_user,'catalog')
         or private.alpha_store_has_permission(v_user,'promotions')
         or private.alpha_store_has_permission(v_user,'setup')) then
      raise exception 'You do not have permission to publish Store changes.' using errcode='42501';
    end if;
  elsif p_command = 'send_notification' then
    perform private.alpha_store_require_permission(v_user,'players');
  elsif p_command not in (
    'get_store_state','purchase','gift_item','redeem_code','claim_daily_reward',
    'claim_start_coins','open_mystery_box','open_box','submit_support_ticket',
    'get_notifications','mark_notifications_read'
  ) then
    raise exception 'Unknown Alpha Store command: %', p_command using errcode='22023';
  end if;

  if p_command = 'get_store_state' then
    insert into private.alpha_coin_wallets (account_id) values (v_user) on conflict (account_id) do nothing;
    insert into private.alpha_store_player_state (user_id) values (v_user) on conflict (user_id) do nothing;
    select w.balance into v_balance from private.alpha_coin_wallets w where w.account_id = v_user;
    select coalesce(jsonb_agg(o.cosmetic_id order by o.cosmetic_id),'[]'::jsonb) into v_owned
    from public.cosmetic_ownership o where o.user_id = v_user;
    select coalesce(jsonb_agg(e.cosmetic_id order by e.cosmetic_id),'[]'::jsonb) into v_equipped
    from public.cosmetic_equipped e where e.user_id = v_user;
    select ps.streak, ps.last_daily_claim into v_streak, v_last_claim
    from private.alpha_store_player_state ps where ps.user_id = v_user;
    select coalesce(jsonb_agg(jsonb_build_object(
      'from', coalesce(p.username,'AlphaPlayer'),
      'itemId', s.item_id,
      'message', coalesce(s.metadata->>'message',''),
      'at', s.created_at
    ) order by s.created_at desc),'[]'::jsonb) into v_gifts
    from private.alpha_store_purchases s
    left join public.profiles p on p.id = s.buyer_id
    where s.recipient_id = v_user and s.purchase_type = 'gift' and s.refunded is false;
    select jsonb_build_object('big',i.big_threshold,'on',i.notifications) into v_integrations
      from private.alpha_store_integrations i where i.singleton is true;
    select coalesce(jsonb_agg(i.value->>'id' order by i.value->>'id'),'[]'::jsonb) into v_sold_out
      from jsonb_array_elements(coalesce(v_config->'items','[]'::jsonb)) i(value)
      where coalesce(nullif(i.value->>'stock','')::bigint,0)>0
        and (select count(*) from private.alpha_store_purchases p where p.refunded is false and (p.item_id=i.value->>'id' or p.metadata->'purchased_item_ids' @> jsonb_build_array(i.value->>'id')) )
            >= coalesce(nullif(i.value->>'stock','')::bigint,0);
    return jsonb_build_object(
      'balance', coalesce(v_balance,0),
      'owned', coalesce(v_owned,'[]'::jsonb),
      'username', v_profile_name,
      'is_admin', v_is_admin,
      'is_founder', v_is_founder,
      'permissions', to_jsonb(v_permissions),
      'role', case when v_is_founder then 'founder' else v_role end,
      'streak', coalesce(v_streak,0),
      'claimed_today', coalesce(v_last_claim = current_date,false),
      'config', v_config,
      'equipped', coalesce(v_equipped,'[]'::jsonb),
      'gifts', coalesce(v_gifts,'[]'::jsonb),
      'integrations', coalesce(v_integrations,'{"big":5000,"on":{"publish":true,"big":true,"payout":true,"sold":false,"refund":false}}'::jsonb),
      'sold_out', coalesce(v_sold_out,'[]'::jsonb)
    );
  end if;

  if p_command = 'save_store_config' then
    v_config := v_args->'config';
    if v_config is null or jsonb_typeof(v_config->'items') <> 'array' then
      raise exception 'Store config must include an items array.';
    end if;
    if jsonb_array_length(v_config->'items') > 500 then raise exception 'Store config contains too many items.'; end if;
    if not (v_config ? 'feat') and v_config->'daily' ? 'feat' then
      v_config := v_config || jsonb_build_object('feat', v_config->'daily'->'feat');
    end if;
    if not (v_config ? 'giftItems') and v_config->'daily' ? 'giftItems' then
      v_config := v_config || jsonb_build_object('giftItems', v_config->'daily'->'giftItems');
    end if;
    update private.alpha_store_config set config = v_config, updated_at = now(), updated_by = v_user where singleton is true;
    if not found then
      insert into private.alpha_store_config(singleton,config,updated_by) values (true,v_config,v_user);
    end if;
    insert into private.alpha_store_versions(version,config,created_by)
    values ((select coalesce(max(v.version),0)+1 from private.alpha_store_versions v),v_config,v_user);
    insert into private.alpha_store_logs(user_id,by_name,body) values(v_user,v_profile_name,'Published Store configuration');
    return 'true'::jsonb;
  end if;

  if p_command = 'purchase' then
    v_item_id := nullif(btrim(v_args->>'id'),'');
    if v_item_id is null then return 'false'::jsonb; end if;
    if exists (select 1 from private.alpha_store_freezes f where f.user_id=v_user and (f.until_at is null or f.until_at>now())) then
      raise exception 'Your Store access is frozen.';
    end if;
    if coalesce((v_daily->'maint'->>'on')::boolean,false) and not v_is_admin then
      raise exception '%', coalesce(v_daily->'maint'->>'msg','The Store is temporarily closed.');
    end if;
    insert into private.alpha_coin_wallets(account_id) values(v_user) on conflict(account_id) do nothing;
    select w.balance into v_balance from private.alpha_coin_wallets w where w.account_id=v_user for update;

    select e.value into v_bundle from jsonb_array_elements(coalesce(v_daily->'bundles','[]'::jsonb)) e(value)
      where e.value->>'id'=v_item_id limit 1;
    if v_bundle is null and v_config->'bundle'->>'id'=v_item_id then v_bundle:=v_config->'bundle'; end if;

    if v_bundle is not null then
      v_components := array(select jsonb_array_elements_text(coalesce(v_bundle->'items','[]'::jsonb)));
      if coalesce(array_length(v_components,1),0)=0 then return 'false'::jsonb; end if;
      v_remove_ids := array(
        select x from unnest(v_components) x
        where not exists(select 1 from public.cosmetic_ownership o where o.user_id=v_user and o.cosmetic_id=x)
      );
      if exists(select 1 from unnest(v_remove_ids) x where private.alpha_store_item_price(v_config,x)<0) then return 'false'::jsonb; end if;
      if coalesce(array_length(v_remove_ids,1),0)=0 then return 'false'::jsonb; end if;
      if coalesce(v_bundle->>'mode','fixed')='pct' then
        select coalesce(sum(coalesce(nullif(i.value->>'price','')::numeric,0)),0)::bigint
          into v_stock
        from jsonb_array_elements(coalesce(v_config->'items','[]'::jsonb)) i(value)
        where i.value->>'id'=any(v_components);
        v_price := greatest(0,round(v_stock * (100-least(90,greatest(0,coalesce(nullif(v_bundle->>'pct','')::numeric,0))))/100)::bigint);
      else
        v_price := greatest(0,coalesce(nullif(v_bundle->>'price','')::bigint,0));
      end if;
      v_item_name := coalesce(v_bundle->>'name',v_item_id);
      v_category := 'bundles';
      if exists(select 1 from unnest(v_components) x where not exists(select 1 from jsonb_array_elements(coalesce(v_config->'items','[]'::jsonb)) i(value) where i.value->>'id'=x)) then return 'false'::jsonb; end if;
      v_components := v_remove_ids;
    else
      select e.value into v_item from jsonb_array_elements(coalesce(v_config->'items','[]'::jsonb)) e(value)
        where e.value->>'id'=v_item_id limit 1;
      if v_item is null then return 'false'::jsonb; end if;
      v_price := private.alpha_store_item_price(v_config,v_item_id);
      if v_price < 0 then return 'false'::jsonb; end if;
      if exists(select 1 from public.cosmetic_ownership o where o.user_id=v_user and o.cosmetic_id=v_item_id) then return 'false'::jsonb; end if;
      v_item_name := coalesce(v_item->>'name',v_item_id);
      v_category := coalesce(v_item->>'cat','shop');
      v_components := array[v_item_id];
    end if;

    if coalesce(v_balance,0)<v_price then return 'false'::jsonb; end if;
    if v_price > 0 then
      v_new_balance := private.alpha_store_change_balance(v_user,-v_price,'store-purchase:'||gen_random_uuid()::text,
        'Store purchase: '||v_item_name,v_item_id);
    else
      v_new_balance := coalesce(v_balance,0);
    end if;
    foreach v_item_id in array v_components loop
      insert into public.cosmetic_ownership(user_id,cosmetic_id) values(v_user,v_item_id) on conflict(user_id,cosmetic_id) do nothing;
    end loop;
    insert into private.alpha_store_purchases(buyer_id,item_id,item_name,category,price,purchase_type,metadata)
      values(v_user,coalesce(v_args->>'id',''),v_item_name,v_category,v_price,'purchase',
        jsonb_build_object('purchased_item_ids',to_jsonb(v_components)));
    return 'true'::jsonb;
  end if;

  if p_command = 'gift_item' then
    v_item_id := nullif(btrim(v_args->>'itemId'),'');
    v_to := nullif(btrim(v_args->>'to'),'');
    v_message := left(coalesce(v_args->>'message',''),120);
    if v_item_id is null or v_to is null or v_to !~ '^[A-Za-z0-9_]{3,16}$' then
      return jsonb_build_object('ok',false,'message','Enter a valid Alpha Account name.','balance',coalesce(v_balance,0));
    end if;
    if exists(select 1 from private.alpha_store_freezes f where f.user_id=v_user and (f.until_at is null or f.until_at>now())) then
      raise exception 'Your Store access is frozen.';
    end if;
    if coalesce((v_daily->'maint'->>'on')::boolean,false) and not v_is_admin then raise exception '%', coalesce(v_daily->'maint'->>'msg','The Store is temporarily closed.'); end if;
    if not coalesce((v_daily->>'gifting')::boolean,true) then
      return jsonb_build_object('ok',false,'message','Gifting is currently disabled.','balance',coalesce(v_balance,0));
    end if;
    select p.id,p.username into v_recipient,v_target_name from public.profiles p
      where lower(p.username)=lower(v_to) limit 1;
    if v_recipient is null then
      return jsonb_build_object('ok',false,'message','Alpha Account not found.','balance',coalesce(v_balance,0));
    end if;
    if v_recipient=v_user then
      return jsonb_build_object('ok',false,'message','You cannot gift an item to yourself.','balance',coalesce(v_balance,0));
    end if;
    perform pg_advisory_xact_lock(hashtext(v_recipient::text||':'||v_item_id));
    select e.value into v_item from jsonb_array_elements(coalesce(v_config->'items','[]'::jsonb)) e(value)
      where e.value->>'id'=v_item_id limit 1;
    if v_item is null then return jsonb_build_object('ok',false,'message','That item is not available.','balance',coalesce(v_balance,0)); end if;
    if v_item->>'cat'=any(array(select jsonb_array_elements_text(coalesce(v_daily->'giftOpt'->'no','[]'::jsonb)))) then
      return jsonb_build_object('ok',false,'message','This item cannot be gifted.','balance',coalesce(v_balance,0));
    end if;
    if exists(select 1 from public.cosmetic_ownership o where o.user_id=v_recipient and o.cosmetic_id=v_item_id) then
      return jsonb_build_object('ok',false,'message','That player already owns this item.','balance',coalesce(v_balance,0));
    end if;
    if coalesce(nullif(v_daily->'giftOpt'->>'max','')::integer,5)>0
       and (select count(*) from private.alpha_store_purchases p where p.buyer_id=v_user and p.purchase_type='gift' and p.created_at::date=current_date)
          >= coalesce(nullif(v_daily->'giftOpt'->>'max','')::integer,5) then
      return jsonb_build_object('ok',false,'message','You have reached today’s gift limit.','balance',coalesce(v_balance,0));
    end if;
    v_price := private.alpha_store_item_price(v_config,v_item_id);
    if v_price<0 then return jsonb_build_object('ok',false,'message','That item is no longer available.','balance',coalesce(v_balance,0)); end if;
    insert into private.alpha_coin_wallets(account_id) values(v_user) on conflict(account_id) do nothing;
    select w.balance into v_balance from private.alpha_coin_wallets w where w.account_id=v_user for update;
    if coalesce(v_balance,0)<v_price then return jsonb_build_object('ok',false,'message','Not enough AlphaCoins for this gift.','balance',coalesce(v_balance,0)); end if;
    if v_price>0 then
      v_new_balance := private.alpha_store_change_balance(v_user,-v_price,'store-gift:'||gen_random_uuid()::text,
        'Gift to '||v_target_name||': '||coalesce(v_item->>'name',v_item_id),v_item_id);
    else v_new_balance:=coalesce(v_balance,0); end if;
    insert into public.cosmetic_ownership(user_id,cosmetic_id) values(v_recipient,v_item_id) on conflict(user_id,cosmetic_id) do nothing;
    insert into private.alpha_store_purchases(buyer_id,recipient_id,item_id,item_name,category,price,purchase_type,metadata)
      values(v_user,v_recipient,v_item_id,coalesce(v_item->>'name',v_item_id),coalesce(v_item->>'cat','shop'),v_price,'gift',
        jsonb_build_object('message',case when coalesce((v_daily->'giftOpt'->>'msg')::boolean,true) then v_message else '' end,'purchased_item_ids',jsonb_build_array(v_item_id)));
    insert into private.alpha_store_notifications(user_id,notification_type,title,body)
      values(v_recipient,'gift','You received a gift',v_profile_name||' sent you '||coalesce(v_item->>'name',v_item_id)||
        case when v_message<>'' and coalesce((v_daily->'giftOpt'->>'msg')::boolean,true) then ': '||v_message else '' end);
    return jsonb_build_object('ok',true,'message','Gift sent to '||v_target_name||'.','balance',v_new_balance);
  end if;

  if p_command = 'redeem_code' then
    v_code := upper(btrim(coalesce(v_args->>'code','')));
    if v_code='' then return jsonb_build_object('ok',false,'message','Enter a code.','balance',coalesce(v_balance,0),'owned','[]'::jsonb); end if;
    select * into v_code_row from private.alpha_store_codes c where c.code=v_code for update;
    if not found then return jsonb_build_object('ok',false,'message','That code is not valid.','balance',coalesce(v_balance,0),'owned','[]'::jsonb); end if;
    if exists(select 1 from private.alpha_store_code_claims c where c.code=v_code and c.user_id=v_user) then
      return jsonb_build_object('ok',false,'message','You have already redeemed this code.','balance',coalesce(v_balance,0),'owned','[]'::jsonb);
    end if;
    if v_code_row.used_count>=v_code_row.max_uses then
      return jsonb_build_object('ok',false,'message','This code has reached its redemption limit.','balance',coalesce(v_balance,0),'owned','[]'::jsonb);
    end if;
    if v_code_row.reward_type='coins' then
      v_amount := (v_code_row.reward_value #>> '{}')::bigint;
      if v_amount<=0 then return jsonb_build_object('ok',false,'message','This code has an invalid reward.','balance',coalesce(v_balance,0),'owned','[]'::jsonb); end if;
      v_new_balance := private.alpha_store_change_balance(v_user,v_amount,'store-code:'||v_code,'Redeemed code '||v_code,null);
      v_message := '+'||v_amount::text||' AlphaCoins added.';
    else
      v_item_id := v_code_row.reward_value #>> '{}';
      if v_item_id is null or v_item_id='' then return jsonb_build_object('ok',false,'message','This code has an invalid item reward.','balance',coalesce(v_balance,0),'owned','[]'::jsonb); end if;
      if exists(select 1 from public.cosmetic_ownership o where o.user_id=v_user and o.cosmetic_id=v_item_id) then
        return jsonb_build_object('ok',false,'message','You already own this item.','balance',coalesce(v_balance,0),'owned','[]'::jsonb);
      end if;
      insert into public.cosmetic_ownership(user_id,cosmetic_id) values(v_user,v_item_id) on conflict(user_id,cosmetic_id) do nothing;
      select coalesce(w.balance,0) into v_new_balance from private.alpha_coin_wallets w where w.account_id=v_user;
      v_message := 'Item added to your collection.';
    end if;
    insert into private.alpha_store_code_claims(code,user_id) values(v_code,v_user);
    update private.alpha_store_codes set used_count=used_count+1,updated_at=now() where code=v_code;
    select coalesce(jsonb_agg(o.cosmetic_id order by o.cosmetic_id),'[]'::jsonb) into v_owned from public.cosmetic_ownership o where o.user_id=v_user;
    return jsonb_build_object('ok',true,'message',v_message,'balance',coalesce(v_new_balance,0),'owned',coalesce(v_owned,'[]'::jsonb));
  end if;

  if p_command = 'claim_daily_reward' then
    insert into private.alpha_store_player_state(user_id) values(v_user) on conflict(user_id) do nothing;
    select ps.streak,ps.last_daily_claim into v_streak,v_last_claim
      from private.alpha_store_player_state ps where ps.user_id=v_user for update;
    if v_last_claim=current_date then
      select coalesce(w.balance,0) into v_balance from private.alpha_coin_wallets w where w.account_id=v_user;
      return jsonb_build_object('ok',false,'message','You have already claimed today’s reward.','balance',coalesce(v_balance,0),'streak',coalesce(v_streak,0));
    end if;
    if not coalesce((v_daily->'rewards'->>'on')::boolean,true) then
      return jsonb_build_object('ok',false,'message','Daily rewards are currently disabled.','balance',coalesce(v_balance,0),'streak',coalesce(v_streak,0));
    end if;
    v_reward_days := coalesce(v_daily->'rewards'->'days','[]'::jsonb);
    if jsonb_typeof(v_reward_days)<>'array' or jsonb_array_length(v_reward_days)=0 then
      return jsonb_build_object('ok',false,'message','No daily rewards are configured.','balance',coalesce(v_balance,0),'streak',coalesce(v_streak,0));
    end if;
    if v_last_claim is distinct from current_date-1 then v_streak:=0; end if;
    if coalesce(v_daily->'rewards'->>'loop','restart')='restart' then
      v_reward_index:=mod(coalesce(v_streak,0),jsonb_array_length(v_reward_days));
    else
      v_reward_index:=least(coalesce(v_streak,0),jsonb_array_length(v_reward_days)-1);
    end if;
    v_reward:=v_reward_days->v_reward_index;
    if jsonb_typeof(v_reward)='number' then
      v_reward_coins:=(v_reward #>> '{}')::bigint;
      v_reward_item:=null;
    else
      v_reward_coins:=greatest(0,coalesce(nullif(v_reward->>'coins','')::bigint,0));
      v_reward_item:=nullif(v_reward->>'item','');
    end if;
    v_new_streak:=coalesce(v_streak,0)+1;
    if v_reward_coins>0 then
      v_new_balance:=private.alpha_store_change_balance(v_user,v_reward_coins,
        'store-daily:'||current_date::text,'Daily reward day '||v_new_streak,null);
    else
      select coalesce(w.balance,0) into v_new_balance from private.alpha_coin_wallets w where w.account_id=v_user;
      v_new_balance:=coalesce(v_new_balance,0);
    end if;
    if v_reward_item is not null and not exists(select 1 from public.cosmetic_ownership o where o.user_id=v_user and o.cosmetic_id=v_reward_item) then
      insert into public.cosmetic_ownership(user_id,cosmetic_id) values(v_user,v_reward_item) on conflict(user_id,cosmetic_id) do nothing;
    end if;
    update private.alpha_store_player_state set streak=v_new_streak,last_daily_claim=current_date,updated_at=now() where user_id=v_user;
    select coalesce(jsonb_agg(o.cosmetic_id order by o.cosmetic_id),'[]'::jsonb) into v_owned from public.cosmetic_ownership o where o.user_id=v_user;
    v_message := case when v_reward_coins>0 then '+'||v_reward_coins::text||' AlphaCoins' else '' end;
    if v_reward_item is not null then v_message:=concat_ws(' and ',nullif(v_message,''),v_reward_item); end if;
    return jsonb_build_object('ok',true,'message',coalesce(nullif(v_message,''),'Daily reward claimed.'),'balance',v_new_balance,'streak',v_new_streak,'owned',coalesce(v_owned,'[]'::jsonb));
  end if;

  if p_command = 'claim_start_coins' then
    insert into private.alpha_store_player_state(user_id) values(v_user) on conflict(user_id) do nothing;
    select ps.start_claimed into v_is_admin from private.alpha_store_player_state ps where ps.user_id=v_user for update;
    if v_is_admin then
      select coalesce(w.balance,0) into v_balance from private.alpha_coin_wallets w where w.account_id=v_user;
      return jsonb_build_object('ok',false,'message','Starting AlphaCoins have already been claimed.','balance',coalesce(v_balance,0));
    end if;
    v_amount:=greatest(0,coalesce(nullif(v_daily->>'startCoins','')::bigint,100));
    if v_amount=0 then
      return jsonb_build_object('ok',false,'message','Starting AlphaCoins are disabled.','balance',coalesce(v_balance,0));
    end if;
    v_new_balance:=private.alpha_store_change_balance(v_user,v_amount,'store-start-coins','Welcome to AlphaClient Store',null);
    update private.alpha_store_player_state set start_claimed=true,updated_at=now() where user_id=v_user;
    return jsonb_build_object('ok',true,'message','Welcome! '||v_amount::text||' AlphaCoins added.','balance',v_new_balance);
  end if;

  if p_command = 'open_mystery_box' then
    if exists(select 1 from private.alpha_store_freezes f where f.user_id=v_user and (f.until_at is null or f.until_at>now())) then
      raise exception 'Your Store access is frozen.';
    end if;
    if coalesce((v_daily->'maint'->>'on')::boolean,false) and not v_is_admin then raise exception '%', coalesce(v_daily->'maint'->>'msg','The Store is temporarily closed.'); end if;
    insert into private.alpha_store_player_state(user_id) values(v_user) on conflict(user_id) do nothing;
    perform 1 from private.alpha_store_player_state ps where ps.user_id=v_user for update;
    if exists(select 1 from private.alpha_store_daily_box_claims c where c.user_id=v_user and c.claim_date=current_date) then
      return jsonb_build_object('ok',false,'message','You have already opened today’s mystery box.','balance',coalesce(v_balance,0),'amount',0,'item',null);
    end if;
    v_prizes:=coalesce(v_config->'feat'->'prizes',v_daily->'feat'->'prizes');
    if jsonb_typeof(v_prizes)='array' then
      for v_prize_entry in select e.value from jsonb_array_elements(v_prizes) e(value) loop
        v_amount:=greatest(0,coalesce(nullif(v_prize_entry #>> '{}','')::bigint,0));
        if v_amount>0 then v_prize_options:=v_prize_options||jsonb_build_array(jsonb_build_object('type','coins','amount',v_amount)); end if;
      end loop;
    else
      for v_text in select regexp_split_to_table(coalesce(v_prizes #>> '{}',''),',') loop
        v_amount:=greatest(0,coalesce(nullif(btrim(v_text),'')::bigint,0));
        if v_amount>0 then v_prize_options:=v_prize_options||jsonb_build_array(jsonb_build_object('type','coins','amount',v_amount)); end if;
      end loop;
    end if;
    v_gift_items:=coalesce(v_config->'giftItems',v_daily->'giftItems','[]'::jsonb);
    if jsonb_typeof(v_gift_items)='array' then
      for v_gift_entry in select e.value from jsonb_array_elements(v_gift_items) e(value) loop
        v_item_id:=case when jsonb_typeof(v_gift_entry)='string' then v_gift_entry #>> '{}' else v_gift_entry->>'id' end;
        if v_item_id is not null
          and exists(select 1 from jsonb_array_elements(coalesce(v_config->'items','[]'::jsonb)) i(value) where i.value->>'id'=v_item_id)
          and not exists(select 1 from public.cosmetic_ownership o where o.user_id=v_user and o.cosmetic_id=v_item_id)
          and private.alpha_store_item_price(v_config,v_item_id)>=0 then
          select i.value into v_item from jsonb_array_elements(coalesce(v_config->'items','[]'::jsonb)) i(value) where i.value->>'id'=v_item_id limit 1;
          v_prize_options:=v_prize_options||jsonb_build_array(jsonb_build_object('type','item','id',v_item_id,'name',coalesce(v_item->>'name',v_item_id)));
        end if;
      end loop;
    end if;
    if jsonb_array_length(v_prize_options)=0 then
      select coalesce(w.balance,0) into v_balance from private.alpha_coin_wallets w where w.account_id=v_user;
      return jsonb_build_object('ok',false,'message','No mystery-box prizes are configured.','balance',coalesce(v_balance,0),'amount',0,'item',null);
    end if;
    v_prize_entry:=v_prize_options->floor(random()*jsonb_array_length(v_prize_options))::integer;
    v_prize_type:=v_prize_entry->>'type';
    if v_prize_type='coins' then
      v_amount:=(v_prize_entry->>'amount')::bigint;
      v_new_balance:=private.alpha_store_change_balance(v_user,v_amount,'store-mystery:'||current_date::text,'Daily mystery box prize',null);
      v_prize_value:=v_amount::text;
      v_message:='You won '||v_amount::text||' AlphaCoins!';
    else
      v_item_id:=v_prize_entry->>'id';
      insert into public.cosmetic_ownership(user_id,cosmetic_id) values(v_user,v_item_id) on conflict(user_id,cosmetic_id) do nothing;
      select coalesce(w.balance,0) into v_new_balance from private.alpha_coin_wallets w where w.account_id=v_user;
      v_prize_value:=v_item_id;
      v_message:='You won '||coalesce(v_prize_entry->>'name',v_item_id)||'!';
    end if;
    insert into private.alpha_store_daily_box_claims(user_id,claim_date,prize_type,prize_value)
      values(v_user,current_date,v_prize_type,v_prize_value);
    return jsonb_build_object('ok',true,'message',v_message,'balance',coalesce(v_new_balance,0),
      'amount',case when v_prize_type='coins' then v_amount else 0 end,
      'item',case when v_prize_type='item' then v_item_id else null end);
  end if;

  if p_command = 'open_box' then
    if exists(select 1 from private.alpha_store_freezes f where f.user_id=v_user and (f.until_at is null or f.until_at>now())) then raise exception 'Your Store access is frozen.'; end if;
    if coalesce((v_daily->'maint'->>'on')::boolean,false) and not v_is_admin then raise exception '%', coalesce(v_daily->'maint'->>'msg','The Store is temporarily closed.'); end if;
    v_item_id:=nullif(btrim(v_args->>'id'),'');
    select e.value into v_box from jsonb_array_elements(coalesce(v_daily->'boxes','[]'::jsonb)) e(value)
      where e.value->>'id'=v_item_id limit 1;
    if v_box is null or coalesce((v_box->>'hidden')::boolean,false) then
      return jsonb_build_object('ok',false,'message','This box is not available.','balance',coalesce(v_balance,0),'owned','[]'::jsonb,'item',null,'refund',0);
    end if;
    if nullif(v_box->>'until','') is not null and (v_box->>'until')::timestamptz<=now() then
      return jsonb_build_object('ok',false,'message','This box has expired.','balance',coalesce(v_balance,0),'owned','[]'::jsonb,'item',null,'refund',0);
    end if;
    v_box_items:=array(select jsonb_array_elements_text(coalesce(v_box->'items','[]'::jsonb)));
    if coalesce(array_length(v_box_items,1),0)=0 then
      return jsonb_build_object('ok',false,'message','This box has no prizes.','balance',coalesce(v_balance,0),'owned','[]'::jsonb,'item',null,'refund',0);
    end if;
    v_price:=greatest(0,coalesce(nullif(v_box->>'price','')::bigint,0));
    if v_price<=0 then
      return jsonb_build_object('ok',false,'message','This box has an invalid price.','balance',coalesce(v_balance,0),'owned','[]'::jsonb,'item',null,'refund',0);
    end if;
    v_odds:=array[
      coalesce(nullif(split_part(coalesce(v_box->>'odds','50,30,15,4,1'),',',1),'')::numeric,0),
      coalesce(nullif(split_part(coalesce(v_box->>'odds','50,30,15,4,1'),',',2),'')::numeric,0),
      coalesce(nullif(split_part(coalesce(v_box->>'odds','50,30,15,4,1'),',',3),'')::numeric,0),
      coalesce(nullif(split_part(coalesce(v_box->>'odds','50,30,15,4,1'),',',4),'')::numeric,0),
      coalesce(nullif(split_part(coalesce(v_box->>'odds','50,30,15,4,1'),',',5),'')::numeric,0)
    ];
    v_total_weight:=0;
    for v_item_id in select unnest(v_box_items) loop
      select i.value into v_item from jsonb_array_elements(coalesce(v_config->'items','[]'::jsonb)) i(value)
        where i.value->>'id'=v_item_id limit 1;
      if v_item is not null and private.alpha_store_item_price(v_config,v_item_id)<0 then v_item:=null; end if;
      if v_item is not null then
        v_rarity:=coalesce(v_item->>'rar','common');
        v_rarity_index:=case v_rarity when 'common' then 1 when 'rare' then 2 when 'epic' then 3 when 'legendary' then 4 when 'mythic' then 5 else 1 end;
        v_weight:=greatest(0,coalesce(v_odds[v_rarity_index],0));
        v_total_weight:=v_total_weight+v_weight;
      end if;
      v_item:=null;
    end loop;
    v_item:=null;
    if v_total_weight<=0 then
      for v_item_id in select unnest(v_box_items) loop
        select i.value into v_item from jsonb_array_elements(coalesce(v_config->'items','[]'::jsonb)) i(value)
          where i.value->>'id'=v_item_id limit 1;
        if v_item is not null and private.alpha_store_item_price(v_config,v_item_id)>=0 then exit; end if;
      end loop;
    else
      v_roll:=random()*v_total_weight;
      for v_item_id in select unnest(v_box_items) loop
        select i.value into v_item from jsonb_array_elements(coalesce(v_config->'items','[]'::jsonb)) i(value)
          where i.value->>'id'=v_item_id limit 1;
        if v_item is not null and private.alpha_store_item_price(v_config,v_item_id)<0 then v_item:=null; end if;
        if v_item is not null then
          v_rarity:=coalesce(v_item->>'rar','common');
          v_rarity_index:=case v_rarity when 'common' then 1 when 'rare' then 2 when 'epic' then 3 when 'legendary' then 4 when 'mythic' then 5 else 1 end;
          v_weight:=greatest(0,coalesce(v_odds[v_rarity_index],0));
          if v_roll<v_weight then exit; end if;
          v_roll:=v_roll-v_weight;
        end if;
        v_item:=null;
      end loop;
    end if;
    if v_item is null then
      select i.value into v_item from jsonb_array_elements(coalesce(v_config->'items','[]'::jsonb)) i(value)
        where i.value->>'id'=v_box_items[1] limit 1;
    end if;
    if v_item is null then return jsonb_build_object('ok',false,'message','No valid prizes are configured.','balance',coalesce(v_balance,0),'owned','[]'::jsonb,'item',null,'refund',0); end if;
    v_item_id:=v_item->>'id';
    insert into private.alpha_coin_wallets(account_id) values(v_user) on conflict(account_id) do nothing;
    select w.balance into v_balance from private.alpha_coin_wallets w where w.account_id=v_user for update;
    if coalesce(v_balance,0)<v_price then return jsonb_build_object('ok',false,'message','Not enough AlphaCoins for this box.','balance',coalesce(v_balance,0),'owned','[]'::jsonb,'item',null,'refund',0); end if;
    v_new_balance:=private.alpha_store_change_balance(v_user,-v_price,'store-box:'||gen_random_uuid()::text,
      'Mystery box: '||coalesce(v_box->>'name',v_item_id),v_item_id);
    v_refund:=0;
    if exists(select 1 from public.cosmetic_ownership o where o.user_id=v_user and o.cosmetic_id=v_item_id) then
      v_refund_pct:=least(100,greatest(0,coalesce(nullif(v_box->>'refund','')::numeric,66.67)));
      v_refund:=round(v_price*v_refund_pct/100)::bigint;
      if v_refund>0 then
        v_new_balance:=private.alpha_store_change_balance(v_user,v_refund,'store-box-refund:'||gen_random_uuid()::text,
          'Duplicate box prize refund: '||coalesce(v_item->>'name',v_item_id),v_item_id);
        insert into private.alpha_store_bank_ledger(by_name,reason,amount,total,recipients,mode)
          values('Mystery box', 'Duplicate prize refund: '||coalesce(v_item->>'name',v_item_id),v_refund,v_refund,array[v_profile_name],'refund');
      end if;
      v_message:='You received a duplicate '||coalesce(v_item->>'name',v_item_id)||'. '||v_refund::text||' AlphaCoins refunded.';
      v_components:='{}'::text[];
    else
      insert into public.cosmetic_ownership(user_id,cosmetic_id) values(v_user,v_item_id) on conflict(user_id,cosmetic_id) do nothing;
      v_message:='You received '||coalesce(v_item->>'name',v_item_id)||'!';
      v_components:=array[v_item_id];
    end if;
    insert into private.alpha_store_purchases(buyer_id,item_id,item_name,category,price,purchase_type,metadata)
      values(v_user,coalesce(v_box->>'id',v_item_id),coalesce(v_box->>'name','Mystery box'), 'boxes',v_price,'box',
        jsonb_build_object('prize_item_id',v_item_id,'purchased_item_ids',to_jsonb(v_components),'refund',v_refund));
    select coalesce(jsonb_agg(o.cosmetic_id order by o.cosmetic_id),'[]'::jsonb) into v_owned from public.cosmetic_ownership o where o.user_id=v_user;
    return jsonb_build_object('ok',true,'message',v_message,'balance',v_new_balance,'owned',coalesce(v_owned,'[]'::jsonb),'item',v_item_id,'refund',v_refund);
  end if;

  if p_command = 'get_notifications' then
    select coalesce(jsonb_agg(jsonb_build_object('id',n.id::text,'at',n.created_at,'type',n.notification_type,'title',n.title,'text',n.body,'read',n.read_at is not null)
      order by n.created_at desc),'[]'::jsonb) into v_result
    from (select * from private.alpha_store_notifications n where n.user_id=v_user order by n.created_at desc limit 300) n;
    return v_result;
  end if;

  if p_command = 'mark_notifications_read' then
    v_ids:=array(select jsonb_array_elements_text(coalesce(v_args->'ids','[]'::jsonb)));
    update private.alpha_store_notifications set read_at=coalesce(read_at,now())
      where user_id=v_user and id::text=any(v_ids);
    return 'true'::jsonb;
  end if;

  if p_command = 'send_notification' then
    v_to:=nullif(btrim(v_args->>'to'),'');
    v_type:=left(coalesce(v_args->>'type','store'),40);
    v_title:=left(coalesce(v_args->>'title','AlphaClient Store'),120);
    v_message:=left(coalesce(v_args->>'text',''),1000);
    if v_to is null then return jsonb_build_object('ok',false,'message','Recipient is required.'); end if;
    if v_to in ('*','all') then
      insert into private.alpha_store_notifications(user_id,notification_type,title,body)
        select p.id,v_type,v_title,v_message from public.profiles p;
    else
      select p.id into v_target from public.profiles p where lower(p.username)=lower(v_to) limit 1;
      if v_target is null then raise exception 'Alpha Account not found.'; end if;
      insert into private.alpha_store_notifications(user_id,notification_type,title,body)
        values(v_target,v_type,v_title,v_message);
    end if;
    return jsonb_build_object('ok',true);
  end if;

  if p_command = 'submit_support_ticket' then
    v_text:=left(btrim(coalesce(v_args->>'text','')),3000);
    if v_text='' then raise exception 'Describe the issue before submitting the ticket.'; end if;
    insert into private.alpha_store_support_tickets(user_id,player,category,item,item_id,body)
      values(v_user,v_profile_name,left(coalesce(v_args->>'category','General'),100),
        left(coalesce(v_args->>'item',''),160),left(coalesce(v_args->>'itemId',''),120),v_text)
      returning id into v_ticket_id;
    return jsonb_build_object('ok',true,'message','Support ticket submitted.','id',v_ticket_id);
  end if;

  if p_command = 'admin_list_versions' then
    select coalesce(jsonb_agg(jsonb_build_object('id',v.id::text,'version',v.version,'at',v.created_at,'by',coalesce(p.username,'Alpha Admin'),'config',v.config)
      order by v.created_at desc),'[]'::jsonb) into v_result
    from private.alpha_store_versions v left join public.profiles p on p.id=v.created_by;
    return v_result;
  end if;

  if p_command = 'admin_list_players' then
    select coalesce(jsonb_agg(jsonb_build_object('id',x.id::text,'username',x.username,'balance',x.balance,'owned',x.owned)
      order by lower(x.username)),'[]'::jsonb) into v_result
    from (
      select p.id,coalesce(p.username,p.display_name,'AlphaPlayer') username,
        coalesce(w.balance,0) balance,
        coalesce((select jsonb_agg(o.cosmetic_id order by o.cosmetic_id) from public.cosmetic_ownership o where o.user_id=p.id),'[]'::jsonb) owned
      from public.profiles p left join private.alpha_coin_wallets w on w.account_id=p.id
    ) x;
    return v_result;
  end if;

  if p_command = 'admin_list_purchases' then
    select coalesce(jsonb_agg(jsonb_build_object(
      'id',s.id::text,'player',coalesce(p.username,'AlphaPlayer'),'itemId',s.item_id,
      'name',case when s.purchase_type='gift' then s.item_name||' (gift to '||coalesce(r.username,'unknown')||')' else s.item_name end,
      'cat',s.category,'price',s.price,'at',s.created_at,'refunded',s.refunded
    ) order by s.created_at desc),'[]'::jsonb) into v_result
    from private.alpha_store_purchases s
    left join public.profiles p on p.id=s.buyer_id
    left join public.profiles r on r.id=s.recipient_id;
    return v_result;
  end if;

  if p_command = 'admin_give_coins' then
    v_target:=nullif(v_args->>'playerId','')::uuid;
    v_amount:=coalesce(nullif(v_args->>'amount','')::bigint,0);
    if v_amount=0 then raise exception 'Enter a non-zero AlphaCoins amount.'; end if;
    select p.username into v_target_name from public.profiles p where p.id=v_target;
    if v_target is null or v_target_name is null then raise exception 'Alpha Account not found.'; end if;
    v_stock:=private.alpha_store_rank_limit(v_config,case when v_is_founder then 'founder' else v_role end,'give');
    if v_stock is not null and abs(v_amount)>v_stock then raise exception 'Your Store rank can grant or remove up to % AlphaCoins per action.',v_stock; end if;
    v_new_balance:=private.alpha_store_change_balance(v_target,v_amount,'store-admin-coins:'||gen_random_uuid()::text,
      case when v_amount>0 then 'Store staff grant' else 'Store staff removal' end,null);
    return jsonb_build_object('ok',true,'balance',v_new_balance);
  end if;

  if p_command = 'admin_give_item' then
    v_target:=nullif(v_args->>'playerId','')::uuid;
    v_item_id:=nullif(btrim(v_args->>'itemId'),'');
    if v_target is null or v_item_id is null or not exists(select 1 from public.profiles p where p.id=v_target) then
      raise exception 'Select a valid player and item.';
    end if;
    insert into public.cosmetic_ownership(user_id,cosmetic_id) values(v_target,v_item_id) on conflict(user_id,cosmetic_id) do nothing;
    return jsonb_build_object('ok',true);
  end if;

  if p_command = 'admin_remove_item' then
    v_target:=nullif(v_args->>'playerId','')::uuid;
    v_item_id:=nullif(btrim(v_args->>'itemId'),'');
    if v_target is null or v_item_id is null then raise exception 'Select a valid player and item.'; end if;
    delete from public.cosmetic_ownership where user_id=v_target and cosmetic_id=v_item_id;
    delete from public.cosmetic_equipped where user_id=v_target and cosmetic_id=v_item_id;
    return jsonb_build_object('ok',true);
  end if;

  if p_command = 'admin_refund' then
    v_id:=nullif(v_args->'purchase'->>'id','')::uuid;
    if v_id is null then raise exception 'Purchase record is missing.'; end if;
    select * into v_purchase from private.alpha_store_purchases s where s.id=v_id for update;
    if not found or v_purchase.refunded then raise exception 'This purchase was already refunded or no longer exists.'; end if;
    v_stock:=private.alpha_store_rank_limit(v_config,case when v_is_founder then 'founder' else v_role end,'refund');
    if v_stock is not null and v_purchase.price>v_stock then raise exception 'Your Store rank can refund purchases up to % AlphaCoins.',v_stock; end if;
    v_target:=coalesce(v_purchase.recipient_id,v_purchase.buyer_id);
    v_remove_ids:=array(select jsonb_array_elements_text(coalesce(v_purchase.metadata->'purchased_item_ids','[]'::jsonb)));
    if cardinality(v_remove_ids)>0 then
      delete from public.cosmetic_ownership o where o.user_id=v_target and o.cosmetic_id=any(v_remove_ids);
      delete from public.cosmetic_equipped e where e.user_id=v_target and e.cosmetic_id=any(v_remove_ids);
    end if;
    if v_purchase.price>0 then
      v_new_balance:=private.alpha_store_change_balance(v_purchase.buyer_id,v_purchase.price,
        'store-refund:'||v_purchase.id::text,'Store refund: '||v_purchase.item_name,v_purchase.item_id);
    else
      select coalesce(w.balance,0) into v_new_balance from private.alpha_coin_wallets w where w.account_id=v_purchase.buyer_id;
    end if;
    update private.alpha_store_purchases set refunded=true,refunded_at=now() where id=v_id;
    insert into private.alpha_store_notifications(user_id,notification_type,title,body)
      values(v_purchase.buyer_id,'refund','Store purchase refunded',v_purchase.item_name||' was refunded for '||v_purchase.price::text||' AlphaCoins.');
    return jsonb_build_object('ok',true,'message','Purchase refunded.','balance',coalesce(v_new_balance,0),'amount',v_purchase.price,'item',v_purchase.item_name);
  end if;

  if p_command = 'admin_list_codes' then
    select coalesce(jsonb_agg(jsonb_build_object('code',c.code,'type',c.reward_type,'value',c.reward_value #>> '{}','max',c.max_uses,'used',c.used_count)
      order by c.created_at desc),'[]'::jsonb) into v_result from private.alpha_store_codes c;
    return v_result;
  end if;

  if p_command in ('admin_save_code','admin_save_codes') then
    if p_command='admin_save_code' then
      v_code_json:=v_args->'code';
      if v_code_json is null then raise exception 'Code data is required.'; end if;
      v_ids:=array[coalesce(v_code_json->>'code','')];
      v_prize_options:=jsonb_build_array(v_code_json);
    else
      v_prize_options:=coalesce(v_args->'codes','[]'::jsonb);
      if jsonb_typeof(v_prize_options)<>'array' then raise exception 'Codes must be an array.'; end if;
    end if;
    for v_code_json in select e.value from jsonb_array_elements(v_prize_options) e(value) loop
      v_code:=upper(btrim(coalesce(v_code_json->>'code','')));
      v_code_type:=lower(coalesce(v_code_json->>'type','coins'));
      v_code_value:=v_code_json->'value';
      v_code_max:=greatest(1,coalesce(nullif(v_code_json->>'max','')::integer,1));
      if v_code !~ '^[A-Z0-9_-]{3,40}$' or v_code_type not in ('coins','item') or v_code_value is null then
        raise exception 'One of the codes has invalid data.';
      end if;
      insert into private.alpha_store_codes(code,reward_type,reward_value,max_uses)
        values(v_code,v_code_type,v_code_value,v_code_max)
      on conflict(code) do update set reward_type=excluded.reward_type,reward_value=excluded.reward_value,
        max_uses=excluded.max_uses,updated_at=now();
    end loop;
    return jsonb_build_object('ok',true);
  end if;

  if p_command = 'admin_delete_code' then
    v_code:=upper(btrim(coalesce(v_args->>'code','')));
    delete from private.alpha_store_codes where code=v_code;
    return jsonb_build_object('ok',true);
  end if;

  if p_command = 'admin_bank_state' then
    select coalesce(sum(p.price),0) into v_collected from private.alpha_store_purchases p where p.refunded is false;
    select coalesce(sum(l.total),0) into v_distributed from private.alpha_store_bank_ledger l;
    select coalesce(jsonb_agg(jsonb_build_object('id',l.id::text,'at',l.created_at,'by',l.by_name,'reason',l.reason,
      'amount',l.amount,'total',l.total,'recipients',to_jsonb(l.recipients),'mode',l.mode) order by l.created_at desc),'[]'::jsonb)
      into v_result from private.alpha_store_bank_ledger l;
    return jsonb_build_object('balance',v_collected-v_distributed,'collected',v_collected,'distributed',v_distributed,'ledger',v_result);
  end if;

  if p_command = 'admin_bank_payout' then
    v_player_ids:=array(select distinct x::uuid from jsonb_array_elements_text(coalesce(v_args->'playerIds','[]'::jsonb)) x);
    v_amount:=greatest(0,coalesce(nullif(v_args->>'amount','')::bigint,0));
    v_message:=left(btrim(coalesce(v_args->>'reason','')),160);
    if cardinality(v_player_ids)=0 or v_amount<=0 or v_message='' then
      return jsonb_build_object('ok',false,'message','Choose recipients, an amount and a reason.');
    end if;
    select coalesce(sum(p.price),0) into v_collected from private.alpha_store_purchases p where p.refunded is false;
    select coalesce(sum(l.total),0) into v_distributed from private.alpha_store_bank_ledger l;
    v_bank_balance:=v_collected-v_distributed;
    v_price:=v_amount*cardinality(v_player_ids);
    if v_price>v_bank_balance then
      return jsonb_build_object('ok',false,'message','The Bank does not have enough coins.','state',jsonb_build_object('balance',v_bank_balance,'collected',v_collected,'distributed',v_distributed));
    end if;
    v_names:='{}'::text[];
    foreach v_target in array v_player_ids loop
      select coalesce(p.username,p.display_name,'AlphaPlayer') into v_target_name from public.profiles p where p.id=v_target;
      if v_target_name is null then raise exception 'One of the selected Alpha Accounts no longer exists.'; end if;
      perform private.alpha_store_change_balance(v_target,v_amount,
        'store-bank:'||gen_random_uuid()::text,'Alpha Store Bank payout: '||v_message,null);
      v_names:=array_append(v_names,v_target_name);
      insert into private.alpha_store_notifications(user_id,notification_type,title,body)
        values(v_target,'coins','AlphaCoins payout','You received '||v_amount::text||' AlphaCoins from the Alpha Store Bank.');
    end loop;
    insert into private.alpha_store_bank_ledger(by_name,reason,amount,total,recipients,mode)
      values(v_profile_name,v_message,v_amount,v_price,v_names,'payout');
    select coalesce(sum(p.price),0) into v_collected from private.alpha_store_purchases p where p.refunded is false;
    select coalesce(sum(l.total),0) into v_distributed from private.alpha_store_bank_ledger l;
    return jsonb_build_object('ok',true,'message','Bank payout completed.','amount',v_amount,'recipient_count',cardinality(v_player_ids),'state',jsonb_build_object('balance',v_collected-v_distributed,'collected',v_collected,'distributed',v_distributed));
  end if;

  if p_command = 'admin_list_staff' then
    select coalesce(jsonb_agg(jsonb_build_object('id',x.id,'username',x.username,'role',x.role,'perms',to_jsonb(x.perms))
      order by case when x.role='founder' then 0 else 1 end,lower(x.username)),'[]'::jsonb) into v_result
    from (
      select case when p.id=v_user then 'me' else p.id::text end id,coalesce(p.username,p.display_name,'Alpha Founder') username,
        'founder'::text role,array['overview','catalog','promotions','players','bank','setup']::text[] perms
      from public.profiles p where private.alpha_store_is_founder(p.id)
      union all
      select s.user_id::text id,coalesce(p.username,p.display_name,'Alpha Staff') username,s.role,
        case when cardinality(s.permissions)>0 then s.permissions else private.alpha_store_role_groups(s.role) end perms
      from private.alpha_store_staff s join public.profiles p on p.id=s.user_id
      where not private.alpha_store_is_founder(s.user_id)
    ) x;
    return v_result;
  end if;

  if p_command = 'admin_save_staff' then
    v_member:=v_args->'member';
    if v_member is null then raise exception 'Staff member data is required.'; end if;
    v_target:=null;
    if nullif(v_member->>'id','') is not null and v_member->>'id'<>'me' then
      begin v_target:=(v_member->>'id')::uuid; exception when invalid_text_representation then v_target:=null; end;
    end if;
    if v_target is null then
      select p.id into v_target from public.profiles p where lower(p.username)=lower(btrim(coalesce(v_member->>'username',''))) limit 1;
    end if;
    if v_target is null then raise exception 'Alpha Account not found. Enter the exact Alpha Account username.'; end if;
    if private.alpha_store_is_founder(v_target) then raise exception 'Founder access cannot be assigned or changed here.' using errcode='42501'; end if;
    v_role:=lower(coalesce(v_member->>'role','moderator'));
    if v_role='designer' then v_role:='developer'; end if;
    if v_role='founder' then raise exception 'Founder access cannot be assigned.' using errcode='42501'; end if;
    if v_role not in ('trial_moderator','moderator','senior_moderator','admin','senior_admin','platform_admin','manager','developer','owner','custom') then v_role:='custom'; end if;
    v_perms:=array(
      select x from jsonb_array_elements_text(coalesce(v_member->'perms','[]'::jsonb)) x
      where x in ('overview','catalog','promotions','players','bank','setup')
    );
    if cardinality(coalesce(v_perms,'{}'::text[]))=0 and v_role<>'custom' then v_perms:=private.alpha_store_role_groups(v_role); end if;
    insert into private.alpha_store_staff(user_id,role,permissions,updated_by)
      values(v_target,v_role,coalesce(v_perms,'{}'::text[]),v_user)
    on conflict(user_id) do update set role=excluded.role,permissions=excluded.permissions,updated_at=now(),updated_by=v_user;
    return jsonb_build_object('ok',true);
  end if;

  if p_command = 'admin_remove_staff' then
    if coalesce(v_args->>'id','')='me' then raise exception 'Founder access cannot be removed.'; end if;
    v_target:=(v_args->>'id')::uuid;
    if private.alpha_store_is_founder(v_target) then raise exception 'Founder access cannot be removed.' using errcode='42501'; end if;
    delete from private.alpha_store_staff where user_id=v_target;
    return jsonb_build_object('ok',true);
  end if;

  if p_command = 'admin_log' then
    v_text:=left(btrim(coalesce(v_args->'entry'->>'text','')),500);
    if v_text<>'' then insert into private.alpha_store_logs(user_id,by_name,body) values(v_user,v_profile_name,v_text); end if;
    return 'true'::jsonb;
  end if;

  if p_command = 'admin_list_logs' then
    select coalesce(jsonb_agg(jsonb_build_object('id',l.id::text,'at',l.created_at,'by',l.by_name,'text',l.body)
      order by l.created_at desc),'[]'::jsonb) into v_result
    from (select * from private.alpha_store_logs order by created_at desc limit 500) l;
    return v_result;
  end if;

  if p_command = 'admin_get_mod_state' then
    select m.state into v_result from private.alpha_store_mod_state m where m.singleton is true;
    return coalesce(v_result,'{"cases":[],"notes":{},"watch":[],"frozen":[],"dismissed":[],"requests":[],"strikes":{},"appeals":[],"links":[],"tags":{},"tasks":[],"handover":{"text":"","by":"","at":""},"reports":[],"watchWhy":{},"policy":{"rapidN":4,"rapidH":6,"bigSpend":5000,"refunds":2,"refundDays":14,"strikeFreeze":3,"strikeDays":90,"slaH":48,"maxOpen":8,"autoFreeze":0,"autoFreezeDays":7}}'::jsonb);
  end if;

  if p_command = 'admin_save_mod_state' then
    v_result:=coalesce(v_args->'state','{}'::jsonb);
    insert into private.alpha_store_mod_state(singleton,state,updated_by) values(true,v_result,v_user)
    on conflict(singleton) do update set state=excluded.state,updated_at=now(),updated_by=v_user;
    return 'true'::jsonb;
  end if;

  if p_command = 'admin_freeze_player' then
    v_to:=btrim(coalesce(v_args->>'player',''));
    select p.id into v_target from public.profiles p where lower(p.username)=lower(v_to) limit 1;
    if v_target is null then raise exception 'Alpha Account not found.'; end if;
    v_until:=nullif(v_args->>'until','')::timestamptz;
    insert into private.alpha_store_freezes(user_id,reason,until_at,created_by)
      values(v_target,left(coalesce(v_args->>'reason',''),300),v_until,v_user)
    on conflict(user_id) do update set reason=excluded.reason,until_at=excluded.until_at,created_by=v_user,created_at=now();
    return jsonb_build_object('ok',true);
  end if;

  if p_command = 'admin_unfreeze_player' then
    v_to:=btrim(coalesce(v_args->>'player',''));
    select p.id into v_target from public.profiles p where lower(p.username)=lower(v_to) limit 1;
    if v_target is not null then delete from private.alpha_store_freezes where user_id=v_target; end if;
    return jsonb_build_object('ok',true);
  end if;

  if p_command = 'admin_get_team_data' then
    select t.data into v_result from private.alpha_store_team_data t where t.singleton is true;
    return coalesce(v_result,'{"shifts":[],"approvals":[],"train":{}}'::jsonb);
  end if;

  if p_command = 'admin_save_team_data' then
    v_result:=coalesce(v_args->'data','{"shifts":[],"approvals":[],"train":{}}'::jsonb);
    insert into private.alpha_store_team_data(singleton,data,updated_by) values(true,v_result,v_user)
    on conflict(singleton) do update set data=excluded.data,updated_at=now(),updated_by=v_user;
    return 'true'::jsonb;
  end if;

  if p_command = 'admin_list_support_tickets' then
    select coalesce(jsonb_agg(jsonb_build_object('id',t.id,'player',t.player,'category',t.category,'item',t.item,
      'itemId',t.item_id,'text',t.body,'at',t.created_at,'status',t.status,'case',t.case_ref,'doneAt',t.done_at,'by',t.updated_by)
      order by t.created_at desc),'[]'::jsonb) into v_result
    from private.alpha_store_support_tickets t;
    return v_result;
  end if;

  if p_command = 'admin_update_support_ticket' then
    v_ticket_id:=coalesce(v_args->>'id','');
    v_status:=left(coalesce(v_args->>'status','open'),40);
    v_case:=left(coalesce(v_args->>'case',''),120);
    v_done_at:=nullif(v_args->>'doneAt','')::timestamptz;
    update private.alpha_store_support_tickets
      set status=v_status,case_ref=v_case,done_at=v_done_at,updated_by=v_profile_name,updated_at=now()
      where id=v_ticket_id;
    if not found then raise exception 'Support ticket not found.'; end if;
    return jsonb_build_object('ok',true);
  end if;

  if p_command = 'admin_send_reply' then
    v_to:=btrim(coalesce(v_args->>'player',''));
    select p.id into v_target from public.profiles p where lower(p.username)=lower(v_to) limit 1;
    if v_target is null then raise exception 'Alpha Account not found.'; end if;
    v_message:=left(btrim(coalesce(v_args->>'text','')),2000);
    if v_message='' then raise exception 'Reply text is required.'; end if;
    if nullif(v_args->>'ticket','') is not null
       and not exists(select 1 from private.alpha_store_support_tickets t where t.id=v_args->>'ticket' and t.user_id=v_target) then
      raise exception 'Support ticket does not belong to this Alpha Account.';
    end if;
    v_title:=left('Support reply'||case when nullif(v_args->>'template','') is not null then ' · '||(v_args->>'template') else '' end,120);
    if nullif(v_args->>'ticket','') is not null then v_message:='Ticket '||(v_args->>'ticket')||': '||v_message; end if;
    insert into private.alpha_store_notifications(user_id,notification_type,title,body)
      values(v_target,'store',v_title,v_message);
    return jsonb_build_object('ok',true);
  end if;

  if p_command = 'admin_get_integrations' then
    select jsonb_build_object('tail',null,'big',i.big_threshold,'on',i.notifications) into v_result
      from private.alpha_store_integrations i where i.singleton is true;
    return coalesce(v_result,'{"tail":null,"big":5000,"on":{"publish":true,"big":true,"payout":true,"sold":false,"refund":false}}'::jsonb);
  end if;

  if p_command = 'admin_save_integrations' then
    v_big:=greatest(1,coalesce(nullif(v_args->>'big','')::bigint,5000));
    v_on:=coalesce(v_args->'on','{"publish":true,"big":true,"payout":true,"sold":false,"refund":false}'::jsonb);
    insert into private.alpha_store_integrations(singleton,big_threshold,notifications,updated_by)
      values(true,v_big,v_on,v_user)
    on conflict(singleton) do update set big_threshold=excluded.big_threshold,notifications=excluded.notifications,updated_at=now(),updated_by=v_user;
    return jsonb_build_object('ok',true);
  end if;

  if p_command = 'admin_test_webhook' then
    return jsonb_build_object('ok',true);
  end if;

  raise exception 'Unhandled Alpha Store command: %', p_command using errcode='22023';
end;
$function$;

CREATE OR REPLACE FUNCTION public.can_manage_capes()
 RETURNS boolean
 LANGUAGE sql
 STABLE SECURITY DEFINER
 SET search_path TO ''
AS $function$ select auth.uid() is not null and private.alpha_store_is_founder(auth.uid()); $function$;


-- Keep Store data private; all reads and writes go through the authenticated RPC.
revoke all on all tables in schema private from public, anon, authenticated;
revoke all on all sequences in schema private from public, anon, authenticated;
revoke all on function public.alpha_store_command(text,jsonb) from public, anon;
grant execute on function public.alpha_store_command(text,jsonb) to authenticated;
revoke all on function public.can_manage_capes() from public, anon;
grant execute on function public.can_manage_capes() to authenticated;

-- Animation metadata is stored with each cape; image bytes stay in the private Storage bucket.
alter table public.capes add column if not exists frames text[] not null default '{}'::text[];
alter table public.capes add column if not exists frame_ms integer not null default 50;
do $migration$ begin
  if not exists(select 1 from pg_constraint where conname='capes_frame_ms_check') then
    alter table public.capes add constraint capes_frame_ms_check check(frame_ms between 20 and 2000);
  end if;
end $migration$;

alter table public.capes enable row level security;
alter table public.user_capes enable row level security;

drop policy if exists "Cape Vault authenticated read" on public.capes;
create policy "Cape Vault authenticated read" on public.capes
  for select to authenticated using (true);
drop policy if exists "Cape Vault Founder insert" on public.capes;
create policy "Cape Vault Founder insert" on public.capes
  for insert to authenticated with check (can_manage_capes());
drop policy if exists "Cape Vault Founder update" on public.capes;
create policy "Cape Vault Founder update" on public.capes
  for update to authenticated using (can_manage_capes()) with check (can_manage_capes());
drop policy if exists "Cape Vault Founder delete" on public.capes;
create policy "Cape Vault Founder delete" on public.capes
  for delete to authenticated using (can_manage_capes());
drop policy if exists "Cape Vault authenticated community idea insert" on public.capes;
create policy "Cape Vault authenticated community idea insert" on public.capes
  for insert to authenticated with check (status='Community Ideas' and created_by=auth.uid());

drop policy if exists "Cape Vault users read own preferences" on public.user_capes;
create policy "Cape Vault users read own preferences" on public.user_capes
  for select to authenticated using (user_id=auth.uid());
drop policy if exists "Cape Vault users insert own preferences" on public.user_capes;
create policy "Cape Vault users insert own preferences" on public.user_capes
  for insert to authenticated with check (user_id=auth.uid());
drop policy if exists "Cape Vault users update own preferences" on public.user_capes;
create policy "Cape Vault users update own preferences" on public.user_capes
  for update to authenticated using (user_id=auth.uid()) with check (user_id=auth.uid());
drop policy if exists "Cape Vault users delete own preferences" on public.user_capes;
create policy "Cape Vault users delete own preferences" on public.user_capes
  for delete to authenticated using (user_id=auth.uid());

grant select,insert,update,delete on public.capes to authenticated;
grant select,insert,update,delete on public.user_capes to authenticated;

insert into storage.buckets(id,name,public,file_size_limit,allowed_mime_types)
values('capes','capes',false,10485760,array['image/png']::text[])
on conflict(id) do nothing;

drop policy if exists "Cape Vault authenticated asset read" on storage.objects;
create policy "Cape Vault authenticated asset read" on storage.objects
  for select to authenticated using (bucket_id='capes');
drop policy if exists "Cape Vault Founder asset upload" on storage.objects;
create policy "Cape Vault Founder asset upload" on storage.objects
  for insert to authenticated with check (bucket_id='capes' and can_manage_capes());
drop policy if exists "Cape Vault Founder asset update" on storage.objects;
create policy "Cape Vault Founder asset update" on storage.objects
  for update to authenticated using (bucket_id='capes' and can_manage_capes())
  with check (bucket_id='capes' and can_manage_capes());
drop policy if exists "Cape Vault Founder asset delete" on storage.objects;
create policy "Cape Vault Founder asset delete" on storage.objects
  for delete to authenticated using (bucket_id='capes' and can_manage_capes());
drop policy if exists "Cape Vault users upload own ideas" on storage.objects;
create policy "Cape Vault users upload own ideas" on storage.objects
  for insert to authenticated with check (
    bucket_id='capes'
    and (storage.foldername(name))[1]='ideas'
    and (storage.foldername(name))[2]=auth.uid()::text
  );

do $migration$
begin
  if not exists(select 1 from pg_publication_tables where pubname='supabase_realtime' and schemaname='public' and tablename='capes') then
    alter publication supabase_realtime add table public.capes;
  end if;
  if not exists(select 1 from pg_publication_tables where pubname='supabase_realtime' and schemaname='public' and tablename='user_capes') then
    alter publication supabase_realtime add table public.user_capes;
  end if;
end
$migration$;

commit;
