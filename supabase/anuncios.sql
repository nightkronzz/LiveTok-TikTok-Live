-- LiveTok · Avisos del creador (pegar en Supabase → SQL Editor → Run, después de lives.sql). Se puede ejecutar varias veces.
--
--  · Nadie lee ni escribe la tabla directamente: solo existen las funciones de abajo.
--  · Leer los avisos es público y no recibe ningún dato de quien los lee.
--  · Escribir y quitar solo lo pueden hacer las cuentas de lt_admins.

create table if not exists public.lt_anuncios (
  id     bigint generated always as identity primary key,
  texto  text not null check (char_length(texto) between 3 and 160),
  enlace text check (enlace is null or (char_length(enlace) <= 300 and enlace ~ '^https://[^[:space:]<>"]+$')),
  at     timestamptz not null default now(),
  hasta  timestamptz not null
);
alter table public.lt_anuncios enable row level security;
revoke all on public.lt_anuncios from anon, authenticated;

create or replace function public.lt_anuncios() returns jsonb
language sql stable security definer set search_path = '' as $$
  select coalesce(jsonb_agg(jsonb_build_object('id', a.id, 'texto', a.texto, 'enlace', a.enlace, 'hasta', a.hasta) order by a.id desc), '[]'::jsonb)
  from (select * from public.lt_anuncios where hasta > now() order by id desc limit 5) a
$$;

create or replace function public.lt_anuncio_poner(p_texto text, p_enlace text default null, p_dias int default 3) returns jsonb
language plpgsql security definer set search_path = '' as $$
begin
  if not exists (select 1 from public.lt_admins where uid = (select auth.uid())) then return jsonb_build_object('ok', false); end if;
  if (select count(*) from public.lt_anuncios where hasta > now()) >= 5 then raise exception 'Ya hay 5 avisos activos. Quita uno antes.'; end if;
  delete from public.lt_anuncios where hasta < now() - interval '30 days';
  insert into public.lt_anuncios (texto, enlace, hasta)
    values (btrim(p_texto), nullif(btrim(coalesce(p_enlace, '')), ''), now() + make_interval(days => least(greatest(coalesce(p_dias, 3), 1), 30)));
  return jsonb_build_object('ok', true);
end $$;

create or replace function public.lt_anuncio_quitar(p_id bigint) returns jsonb
language plpgsql security definer set search_path = '' as $$
begin
  if not exists (select 1 from public.lt_admins where uid = (select auth.uid())) then return jsonb_build_object('ok', false); end if;
  delete from public.lt_anuncios where id = p_id;
  return jsonb_build_object('ok', true);
end $$;

revoke all on function public.lt_anuncios(), public.lt_anuncio_poner(text, text, int), public.lt_anuncio_quitar(bigint) from public, anon, authenticated;
grant execute on function public.lt_anuncios() to anon, authenticated;
grant execute on function public.lt_anuncio_poner(text, text, int), public.lt_anuncio_quitar(bigint) to authenticated;
