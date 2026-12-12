-- Serialize Store publishes so concurrent requests cannot contend while
-- updating the singleton config row and assigning the next version number.
do $patch$
declare
  v_definition text;
  v_old text := '    update private.alpha_store_config set config = v_config, updated_at = now(), updated_by = v_user where singleton is true;';
  v_new text := '    perform pg_advisory_xact_lock(hashtextextended(''alpha_store_config_publish'', 0));' || E'\n' ||
                '    update private.alpha_store_config set config = v_config, updated_at = now(), updated_by = v_user where singleton is true;';
begin
  select pg_get_functiondef('public.alpha_store_command(text,jsonb)'::regprocedure) into v_definition;

  if position('pg_advisory_xact_lock(hashtextextended(''alpha_store_config_publish'', 0))' in v_definition) > 0 then
    null;
  elsif position(v_old in v_definition) = 0 then
    raise exception 'Expected save_store_config UPDATE statement not found.';
  else
    v_definition := replace(v_definition, v_old, v_new);
    execute v_definition;
  end if;
end
$patch$;
