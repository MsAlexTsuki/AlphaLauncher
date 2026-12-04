create table if not exists public.alpha_coins_wallets (
    account_id uuid primary key references auth.users(id) on delete cascade,
    balance bigint not null default 0 check (balance >= 0),
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table if not exists public.alpha_coins_transactions (
    id uuid primary key default gen_random_uuid(),
    account_id uuid not null references auth.users(id) on delete cascade,
    transaction_type text not null check (transaction_type in ('purchase', 'reward', 'admin_adjustment', 'refund')),
    amount bigint not null check (amount <> 0),
    balance_after bigint not null check (balance_after >= 0),
    reference_id text not null,
    request_id uuid not null,
    description text not null default '',
    metadata jsonb not null default '{}'::jsonb,
    created_at timestamptz not null default now(),
    constraint alpha_coins_transactions_account_request_unique unique (account_id, request_id)
);

create index if not exists alpha_coins_transactions_account_created_idx
    on public.alpha_coins_transactions (account_id, created_at desc);

alter table public.alpha_coins_wallets enable row level security;
alter table public.alpha_coins_transactions enable row level security;

drop policy if exists alpha_coins_wallets_select_own on public.alpha_coins_wallets;
create policy alpha_coins_wallets_select_own
    on public.alpha_coins_wallets
    for select to authenticated
    using ((select auth.uid()) = account_id);

drop policy if exists alpha_coins_transactions_select_own on public.alpha_coins_transactions;
create policy alpha_coins_transactions_select_own
    on public.alpha_coins_transactions
    for select to authenticated
    using ((select auth.uid()) = account_id);

revoke all on table public.alpha_coins_wallets from anon, authenticated;
revoke all on table public.alpha_coins_transactions from anon, authenticated;
grant select on table public.alpha_coins_wallets to authenticated;
grant select on table public.alpha_coins_transactions to authenticated;
grant all on table public.alpha_coins_wallets to service_role;
grant all on table public.alpha_coins_transactions to service_role;

create or replace function public.alpha_coins_create_wallet_for_new_user()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
begin
    insert into public.alpha_coins_wallets (account_id)
    values (new.id)
    on conflict (account_id) do nothing;
    return new;
end;
$$;

revoke all on function public.alpha_coins_create_wallet_for_new_user() from public, anon, authenticated;

drop trigger if exists on_auth_user_created_alpha_coins on auth.users;
create trigger on_auth_user_created_alpha_coins
    after insert on auth.users
    for each row execute function public.alpha_coins_create_wallet_for_new_user();

insert into public.alpha_coins_wallets (account_id)
select id from auth.users
on conflict (account_id) do nothing;

create or replace function public.get_my_alpha_coins_wallet()
returns table (
    account_id uuid,
    balance bigint,
    updated_at timestamptz
)
language sql
stable
security invoker
set search_path = ''
as $$
    select w.account_id, w.balance, w.updated_at
    from public.alpha_coins_wallets as w
    where w.account_id = (select auth.uid());
$$;

create or replace function public.get_my_alpha_coins_transactions(p_limit integer default 25)
returns table (
    id uuid,
    transaction_type text,
    amount bigint,
    balance_after bigint,
    reference_id text,
    description text,
    created_at timestamptz
)
language sql
stable
security invoker
set search_path = ''
as $$
    select t.id, t.transaction_type, t.amount, t.balance_after,
           t.reference_id, t.description, t.created_at
    from public.alpha_coins_transactions as t
    where t.account_id = (select auth.uid())
    order by t.created_at desc, t.id desc
    limit greatest(1, least(coalesce(p_limit, 25), 100));
$$;

create or replace function public.spend_alpha_coins(
    p_request_id uuid,
    p_item_id text,
    p_amount bigint,
    p_description text default ''
)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
    v_account_id uuid := auth.uid();
    v_balance bigint;
    v_new_balance bigint;
    v_existing public.alpha_coins_transactions%rowtype;
    v_transaction_id uuid;
    v_description text := coalesce(btrim(p_description), '');
begin
    if v_account_id is null then
        raise exception 'Authentication required' using errcode = '28000';
    end if;
    if p_request_id is null then
        raise exception 'A payment request ID is required' using errcode = '22023';
    end if;
    if p_item_id is null or p_item_id !~ '^[a-zA-Z0-9._:-]{1,120}$' then
        raise exception 'Invalid Alpha Store item ID' using errcode = '22023';
    end if;
    if p_amount is null or p_amount <= 0 then
        raise exception 'Payment amount must be positive' using errcode = '22023';
    end if;
    if char_length(v_description) > 200 then
        raise exception 'Payment description is too long' using errcode = '22023';
    end if;

    insert into public.alpha_coins_wallets (account_id)
    values (v_account_id)
    on conflict (account_id) do nothing;

    select w.balance
      into v_balance
      from public.alpha_coins_wallets as w
     where w.account_id = v_account_id
     for update;

    select t.*
      into v_existing
      from public.alpha_coins_transactions as t
     where t.account_id = v_account_id
       and t.request_id = p_request_id;

    if found then
        if v_existing.transaction_type <> 'purchase'
           or v_existing.reference_id <> p_item_id
           or v_existing.amount <> -p_amount then
            raise exception 'Payment request ID has already been used for a different operation'
                using errcode = '23505';
        end if;
        return jsonb_build_object(
            'status', 'already_processed',
            'transaction_id', v_existing.id,
            'account_id', v_account_id,
            'item_id', p_item_id,
            'amount', p_amount,
            'balance', v_existing.balance_after
        );
    end if;

    if v_balance < p_amount then
        return jsonb_build_object(
            'status', 'insufficient_funds',
            'account_id', v_account_id,
            'item_id', p_item_id,
            'amount', p_amount,
            'balance', v_balance
        );
    end if;

    v_new_balance := v_balance - p_amount;

    update public.alpha_coins_wallets
       set balance = v_new_balance,
           updated_at = now()
     where account_id = v_account_id;

    insert into public.alpha_coins_transactions (
        account_id, transaction_type, amount, balance_after,
        reference_id, request_id, description, metadata
    ) values (
        v_account_id, 'purchase', -p_amount, v_new_balance,
        p_item_id, p_request_id, v_description,
        jsonb_build_object('payment_method', 'alphacoins')
    )
    returning id into v_transaction_id;

    return jsonb_build_object(
        'status', 'success',
        'transaction_id', v_transaction_id,
        'account_id', v_account_id,
        'item_id', p_item_id,
        'amount', p_amount,
        'balance', v_new_balance
    );
end;
$$;

create or replace function public.grant_alpha_coins(
    p_account_id uuid,
    p_request_id uuid,
    p_amount bigint,
    p_reference_id text,
    p_description text default ''
)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
    v_balance bigint;
    v_new_balance bigint;
    v_existing public.alpha_coins_transactions%rowtype;
    v_transaction_id uuid;
    v_description text := coalesce(btrim(p_description), '');
begin
    if coalesce(auth.jwt() ->> 'role', '') <> 'service_role' then
        raise exception 'Server authorization required' using errcode = '42501';
    end if;
    if p_account_id is null or p_request_id is null then
        raise exception 'Account ID and request ID are required' using errcode = '22023';
    end if;
    if p_amount is null or p_amount <= 0 then
        raise exception 'Grant amount must be positive' using errcode = '22023';
    end if;
    if p_reference_id is null or p_reference_id !~ '^[a-zA-Z0-9._:-]{1,120}$' then
        raise exception 'Invalid reward reference' using errcode = '22023';
    end if;
    if char_length(v_description) > 200 then
        raise exception 'Reward description is too long' using errcode = '22023';
    end if;

    insert into public.alpha_coins_wallets (account_id)
    values (p_account_id)
    on conflict (account_id) do nothing;

    select w.balance
      into v_balance
      from public.alpha_coins_wallets as w
     where w.account_id = p_account_id
     for update;

    select t.*
      into v_existing
      from public.alpha_coins_transactions as t
     where t.account_id = p_account_id
       and t.request_id = p_request_id;

    if found then
        if v_existing.transaction_type <> 'reward'
           or v_existing.reference_id <> p_reference_id
           or v_existing.amount <> p_amount then
            raise exception 'Reward request ID has already been used for a different operation'
                using errcode = '23505';
        end if;
        return jsonb_build_object(
            'status', 'already_processed',
            'transaction_id', v_existing.id,
            'account_id', p_account_id,
            'amount', p_amount,
            'balance', v_existing.balance_after
        );
    end if;

    if v_balance > 9223372036854775807 - p_amount then
        raise exception 'AlphaCoins balance limit exceeded' using errcode = '22003';
    end if;

    v_new_balance := v_balance + p_amount;

    update public.alpha_coins_wallets
       set balance = v_new_balance,
           updated_at = now()
     where account_id = p_account_id;

    insert into public.alpha_coins_transactions (
        account_id, transaction_type, amount, balance_after,
        reference_id, request_id, description, metadata
    ) values (
        p_account_id, 'reward', p_amount, v_new_balance,
        p_reference_id, p_request_id, v_description,
        jsonb_build_object('source', 'trusted_server')
    )
    returning id into v_transaction_id;

    return jsonb_build_object(
        'status', 'success',
        'transaction_id', v_transaction_id,
        'account_id', p_account_id,
        'amount', p_amount,
        'balance', v_new_balance
    );
end;
$$;

revoke all on function public.get_my_alpha_coins_wallet() from public, anon;
revoke all on function public.get_my_alpha_coins_transactions(integer) from public, anon;
revoke all on function public.spend_alpha_coins(uuid, text, bigint, text) from public, anon;
revoke all on function public.grant_alpha_coins(uuid, uuid, bigint, text, text) from public, anon, authenticated;

grant execute on function public.get_my_alpha_coins_wallet() to authenticated;
grant execute on function public.get_my_alpha_coins_transactions(integer) to authenticated;
grant execute on function public.spend_alpha_coins(uuid, text, bigint, text) to authenticated;
grant execute on function public.grant_alpha_coins(uuid, uuid, bigint, text, text) to service_role;

comment on table public.alpha_coins_wallets is
    'Shared AlphaCoins wallet keyed by the Supabase Auth UUID used as the stable Alpha Account ID.';
comment on table public.alpha_coins_transactions is
    'Append-only AlphaCoins transaction ledger. Clients can read only their own rows; writes are performed by controlled database functions.';
