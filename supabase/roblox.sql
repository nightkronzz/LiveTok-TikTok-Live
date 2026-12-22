-- LiveTok · puente con Roblox (pegar en Supabase → SQL Editor → Run). Se puede ejecutar varias veces.
--
-- LiveTok (PC, con tu cuenta) --rbx_push--> esta tabla --rbx_pull (con el código)--> servidor de Roblox
--
-- Seguridad:
--  · Nadie puede leer ni escribir las tablas directamente: solo existen las 3 funciones de abajo.
--  · Enviar eventos exige la sesión del dueño. El código solo sirve para LEER, así que si un espectador
--    lo ve en pantalla no puede mandar nada a tu juego.
--  · Los eventos se borran al minuto.

create table if not exists public.rbx_rooms (
  owner      uuid primary key references auth.users (id) on delete cascade,
  code       text not null unique check (code ~ '^[A-Z2-9]{8}$'),
  created_at timestamptz not null default now(),
  seen_at    timestamptz,
  seen       jsonb
);

create table if not exists public.rbx_events (
  id    bigint generated always as identity primary key,
  owner uuid not null references public.rbx_rooms (owner) on delete cascade,
  at    timestamptz not null default clock_timestamp(),
  ev    jsonb not null check (jsonb_typeof(ev) = 'object' and char_length(ev::text) <= 600)
);
create index if not exists rbx_events_owner_id on public.rbx_events (owner, id);

alter table public.rbx_rooms  enable row level security;
alter table public.rbx_events enable row level security;
revoke all on public.rbx_rooms, public.rbx_events from anon, authenticated;

-- Código aleatorio sin letras que se confundan (I, L, O, 0, 1).
create or replace function public.rbx_new_code() returns text
language plpgsql volatile set search_path = '' as $$
declare
  abc constant text := 'ABCDEFGHJKMNPQRSTUVWXYZ23456789';
  b bytea := extensions.gen_random_bytes(8);
  c text := '';
begin
  for i in 0..7 loop c := c || substr(abc, 1 + get_byte(b, i) % 31, 1); end loop;
  return c;
end $$;

-- Tu código (lo crea la primera vez; p_new = true lo cambia) y si hay un juego conectado.
create or replace function public.rbx_room(p_new boolean default false) returns jsonb
language plpgsql security definer set search_path = '' as $$
declare
  me uuid := (select auth.uid());
  r public.rbx_rooms;
begin
  if me is null then raise exception 'Inicia sesión en LiveTok'; end if;
  insert into public.rbx_rooms (owner, code) values (me, public.rbx_new_code()) on conflict (owner) do nothing;
  if p_new then
    update public.rbx_rooms set code = public.rbx_new_code(), seen_at = null, seen = null where owner = me;
  end if;
  select * into r from public.rbx_rooms where owner = me;
  return jsonb_build_object('code', r.code, 'seen', r.seen,
    'online', coalesce(r.seen_at > now() - interval '20 seconds', false));
end $$;

-- LiveTok envía eventos (máximo 50 por llamada y 400 en espera).
create or replace function public.rbx_push(p_events jsonb) returns jsonb
language plpgsql security definer set search_path = '' as $$
declare
  me uuid := (select auth.uid());
  waiting int;
begin
  if me is null then raise exception 'Inicia sesión en LiveTok'; end if;
  if jsonb_typeof(p_events) <> 'array' or jsonb_array_length(p_events) not between 1 and 50 then
    raise exception 'Eventos no válidos';
  end if;
  insert into public.rbx_rooms (owner, code) values (me, public.rbx_new_code()) on conflict (owner) do nothing;
  delete from public.rbx_events where owner = me and at < now() - interval '60 seconds';
  select count(*) into waiting from public.rbx_events where owner = me;
  if waiting > 400 then raise exception 'Demasiados eventos en espera'; end if;
  insert into public.rbx_events (owner, ev)
    select me, t.e from jsonb_array_elements(p_events) with ordinality as t(e, n) order by t.n;
  return (select jsonb_build_object('online', coalesce(seen_at > now() - interval '20 seconds', false), 'seen', seen)
          from public.rbx_rooms where owner = me);
end $$;

-- El juego de Roblox pregunta con el código. La primera vez (p_after = null) solo recibe el punto de partida,
-- para no repetir eventos viejos al entrar.
create or replace function public.rbx_pull(p_code text, p_after bigint default null, p_state jsonb default null) returns jsonb
language plpgsql security definer set search_path = '' as $$
declare
  r public.rbx_rooms;
  evs jsonb;
  cur bigint;
begin
  select * into r from public.rbx_rooms where code = upper(p_code);
  if not found then return jsonb_build_object('ok', false); end if;
  if p_after is null then
    select coalesce(max(id), 0) into cur from public.rbx_events where owner = r.owner;
    evs := '[]'::jsonb;
  else
    select coalesce(jsonb_agg(x.ev order by x.id), '[]'::jsonb), coalesce(max(x.id), p_after) into evs, cur
      from (select id, ev from public.rbx_events
            where owner = r.owner and id > p_after and at > now() - interval '60 seconds'
            order by id limit 50) x;
  end if;
  -- «Conectado» en LiveTok: se escribe como mucho cada 5 segundos.
  if r.seen_at is null or r.seen_at < now() - interval '5 seconds' then
    update public.rbx_rooms set seen_at = now(),
      seen = case when jsonb_typeof(p_state) = 'object' and char_length(p_state::text) <= 400 then p_state else seen end
      where owner = r.owner;
  end if;
  return jsonb_build_object('ok', true, 'cur', cur, 'ev', evs);
end $$;

revoke all on function public.rbx_new_code()              from public, anon, authenticated;
revoke all on function public.rbx_room(boolean)           from public, anon;
revoke all on function public.rbx_push(jsonb)             from public, anon;
revoke all on function public.rbx_pull(text, bigint, jsonb) from public;
grant execute on function public.rbx_room(boolean)        to authenticated;
grant execute on function public.rbx_push(jsonb)          to authenticated;
grant execute on function public.rbx_pull(text, bigint, jsonb) to anon, authenticated;
