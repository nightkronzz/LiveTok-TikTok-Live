-- LiveTok · LIVES y panel del creador (pegar en Supabase → SQL Editor → Run). Se puede ejecutar varias veces.
--
-- Seguridad y privacidad:
--  · Nadie lee ni escribe la tabla directamente: solo existen las funciones de abajo.
--  · p_id es un identificador al azar de cada instalación. Nunca se devuelve a nadie, así que nadie puede tocar la fila de otro.
--  · Para aparecer en LIVES hace falta haber iniciado sesión; verlos es público.
--  · El panel solo responde a las cuentas de lt_admins.
--  · Lo que no se actualiza se borra: «en vivo» caduca a los 3 minutos y la fila entera a los 30 días.

create table if not exists public.lt_presencia (
  id   uuid primary key,
  uid  uuid references auth.users (id) on delete cascade,
  at   timestamptz not null default now(),
  alta timestamptz not null default now(),
  uso  jsonb,
  vivo jsonb
);
create index if not exists lt_presencia_at on public.lt_presencia (at);
create table if not exists public.lt_admins (uid uuid primary key references auth.users (id) on delete cascade);

alter table public.lt_presencia enable row level security;
alter table public.lt_admins    enable row level security;
revoke all on public.lt_presencia, public.lt_admins from anon, authenticated;

-- Se queda solo con redes conocidas y nombres de usuario válidos (la app construye los enlaces con esto).
create or replace function public.lt_redes(p jsonb) returns jsonb
language sql immutable set search_path = '' as $$
  select coalesce(jsonb_agg(jsonb_build_object('p', e->>'p', 'u', e->>'u',
           'v', case when jsonb_typeof(e->'v') = 'number' then e->'v' end,
           't', case when jsonb_typeof(e->'t') = 'number' then e->'t' end)), '[]'::jsonb)
  from (select e from jsonb_array_elements(case when jsonb_typeof(p) = 'array' then p else '[]'::jsonb end) e limit 3) x
  where (e->>'p') in ('tiktok', 'kick', 'twitch') and (e->>'u') ~ '^[A-Za-z0-9_.-]{2,40}$'
$$;

-- Latido de cada LiveTok abierto (una vez por minuto).
create or replace function public.lt_latido(p_id uuid, p_uso jsonb default null, p_vivo jsonb default null) returns jsonb
language plpgsql security definer set search_path = '' as $$
declare
  me uuid := (select auth.uid());
  u jsonb; v jsonb;
begin
  if char_length(coalesce(p_uso::text, '')) > 800 or char_length(coalesce(p_vivo::text, '')) > 1200 then raise exception 'Datos demasiado largos'; end if;
  if jsonb_typeof(p_uso) = 'object' then
    u := jsonb_build_object('nombre', left(p_uso->>'nombre', 40), 'version', left(p_uso->>'version', 12),
                            'preset', left(p_uso->>'preset', 60), 'juego', left(p_uso->>'juego', 40), 'redes', (select coalesce(jsonb_agg(x), '[]'::jsonb)
                              from jsonb_array_elements_text(case when jsonb_typeof(p_uso->'redes') = 'array' then p_uso->'redes' else '[]'::jsonb end) x
                              where x in ('tiktok', 'kick', 'twitch')));
  end if;
  if me is not null and jsonb_typeof(p_vivo) = 'object' then
    v := public.lt_redes(p_vivo->'redes');
    v := case when jsonb_array_length(v) > 0 then jsonb_build_object('nombre', left(p_vivo->>'nombre', 40), 'juego', left(p_vivo->>'juego', 40), 'redes', v) end;
  end if;
  if not exists (select 1 from public.lt_presencia where id = p_id) then
    delete from public.lt_presencia where at < now() - interval '30 days';
    -- Tope contra abusos.
    if (select count(*) from public.lt_presencia) >= 20000 then return jsonb_build_object('ok', false); end if;
  end if;
  insert into public.lt_presencia as t (id, uid, uso, vivo) values (p_id, me, u, v)
    on conflict (id) do update set at = now(), uid = excluded.uid, uso = excluded.uso, vivo = excluded.vivo
    where t.at < now() - interval '5 seconds' or t.uso is distinct from excluded.uso or t.vivo is distinct from excluded.vivo;
  return jsonb_build_object('ok', true);
end $$;

-- Al quitar los permisos se borra todo lo de esa instalación.
create or replace function public.lt_olvidar(p_id uuid) returns jsonb
language sql security definer set search_path = '' as $$
  with d as (delete from public.lt_presencia where id = p_id) select jsonb_build_object('ok', true)
$$;

-- Quién transmite ahora con LiveTok (público, solo quien lo activó).
create or replace function public.lt_vivos() returns jsonb
language sql stable security definer set search_path = '' as $$
  select coalesce(jsonb_agg(x.vivo), '[]'::jsonb) from (
    select vivo from (select distinct on (uid) uid, vivo from public.lt_presencia
      where vivo is not null and at > now() - interval '3 minutes' order by uid, at desc) q
    order by (select coalesce(sum((r->>'v')::numeric), 0) from jsonb_array_elements(q.vivo->'redes') r) desc limit 200) x
$$;

-- Panel del creador.
create or replace function public.lt_panel() returns jsonb
language plpgsql stable security definer set search_path = '' as $$
begin
  if not exists (select 1 from public.lt_admins where uid = (select auth.uid())) then return jsonb_build_object('ok', false); end if;
  return jsonb_build_object('ok', true,
    'ahora', (select count(*) from public.lt_presencia where uso is not null and at > now() - interval '3 minutes'),
    'hoy',   (select count(*) from public.lt_presencia where uso is not null and at > now() - interval '1 day'),
    'semana',(select count(*) from public.lt_presencia where uso is not null and at > now() - interval '7 days'),
    'mes',   (select count(*) from public.lt_presencia where uso is not null and at > now() - interval '30 days'),
    'nuevos',(select count(*) from public.lt_presencia where uso is not null and alta > now() - interval '7 days'),
    'lista', (select coalesce(jsonb_agg(uso || jsonb_build_object('hace', extract(epoch from now() - at)::int) order by at desc), '[]'::jsonb)
              from (select uso, at from public.lt_presencia where uso is not null and at > now() - interval '7 days' order by at desc limit 500) z));
end $$;

revoke all on function public.lt_redes(jsonb) from public, anon, authenticated;
revoke all on function public.lt_latido(uuid, jsonb, jsonb), public.lt_olvidar(uuid), public.lt_vivos(), public.lt_panel() from public;
grant execute on function public.lt_latido(uuid, jsonb, jsonb), public.lt_olvidar(uuid), public.lt_vivos() to anon, authenticated;
grant execute on function public.lt_panel() to authenticated;
revoke all on function public.lt_panel() from anon;

-- Dar acceso al panel (cambiar el correo):
-- insert into public.lt_admins select id from auth.users where email = 'CORREO' on conflict do nothing;