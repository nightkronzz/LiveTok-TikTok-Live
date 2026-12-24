-- LiveTok · Presets y diseños de la comunidad (pegar en Supabase → SQL Editor → Run, después de lives.sql). Se puede ejecutar varias veces.
--
--  · Nadie lee ni escribe las tablas directamente: solo existen las funciones de abajo.
--  · Ver y copiar es público. Publicar, dar like y avisar de un problema necesita cuenta de LiveTok.
--  · De quien publica solo se enseña el nombre que escribe. Al borrar la cuenta se borra lo suyo.
--  · Con 5 avisos de cuentas distintas algo deja de verse hasta que lo revisa una cuenta de lt_admins.

create table if not exists public.lt_comunidad (
  id          bigint generated always as identity primary key,
  uid         uuid not null references auth.users (id) on delete cascade,
  autor       text not null check (char_length(autor) between 2 and 30),
  tipo        text not null check (tipo in ('reglas', 'diseno')),
  nombre      text not null check (char_length(nombre) between 3 and 50),
  descripcion text not null check (char_length(descripcion) between 10 and 300),
  juego       text not null check (char_length(juego) between 1 and 60),
  reglas      int not null default 0,
  codigo      text not null check (char_length(codigo) <= 60000 and codigo ~ '^LT1\.[A-Za-z0-9_-]+$'),
  likes       int not null default 0,
  copias      int not null default 0,
  oculto      boolean not null default false,
  revisado    boolean not null default false,
  at          timestamptz not null default now()
);
create index if not exists lt_comunidad_populares on public.lt_comunidad (tipo, likes desc, id desc) where not oculto;
create index if not exists lt_comunidad_uid on public.lt_comunidad (uid);

create table if not exists public.lt_comunidad_votos (
  id   bigint not null references public.lt_comunidad (id) on delete cascade,
  uid  uuid not null references auth.users (id) on delete cascade,
  que  text not null check (que in ('like', 'copia', 'aviso')),
  nota text check (nota is null or char_length(nota) <= 200),
  at   timestamptz not null default now(),
  primary key (id, uid, que)
);
alter table public.lt_comunidad       enable row level security;
alter table public.lt_comunidad_votos enable row level security;
revoke all on public.lt_comunidad, public.lt_comunidad_votos from anon, authenticated;

create or replace function public.lt_com_es_admin() returns boolean
language sql stable security definer set search_path = '' as $$ select exists (select 1 from public.lt_admins where uid = (select auth.uid())) $$;

-- Una página de 24. De los diseños se manda también el código, porque se enseñan ya puestos.
create or replace function public.lt_com_lista(p_tipo text, p_orden text default 'populares', p_buscar text default '', p_juego text default '', p_desde int default 0) returns jsonb
language sql stable security definer set search_path = '' as $$
  with yo as (select auth.uid() as uid, public.lt_com_es_admin() as admin),
  q as (select replace(replace(replace(left(btrim(coalesce(p_buscar, '')), 40), '\', '\\'), '%', '\%'), '_', '\_') as t),
  l as (
    select c.* from public.lt_comunidad c, yo, q
    where c.tipo = p_tipo and (not c.oculto or yo.admin or c.uid = yo.uid)
      and (coalesce(p_juego, '') = '' or c.juego = p_juego)
      and (coalesce(p_orden, '') <> 'mios' or c.uid = yo.uid)
      and (q.t = '' or c.nombre ilike '%' || q.t || '%' or c.descripcion ilike '%' || q.t || '%' or c.autor ilike '%' || q.t || '%' or c.juego ilike '%' || q.t || '%')
    order by case when p_orden in ('nuevos', 'mios') then 0 when p_orden = 'copiados' then c.copias else c.likes end desc, c.id desc
    limit 25 offset least(greatest(coalesce(p_desde, 0), 0), 5000)
  )
  select jsonb_build_object(
    'list', coalesce((select jsonb_agg(jsonb_build_object('id', x.id, 'autor', x.autor, 'tipo', x.tipo, 'nombre', x.nombre, 'desc', x.descripcion, 'juego', x.juego, 'reglas', x.reglas,
        'likes', x.likes, 'copias', x.copias, 'at', x.at, 'oculto', x.oculto, 'mio', x.uid = yo.uid,
        'gusta', exists (select 1 from public.lt_comunidad_votos v where v.id = x.id and v.uid = yo.uid and v.que = 'like'),
        'codigo', case when x.tipo = 'diseno' then x.codigo end) order by x.n)
      from (select l.*, row_number() over () as n from l) x, yo where x.n <= 24), '[]'::jsonb),
    'mas', (select count(*) > 24 from l),
    'juegos', case when p_tipo = 'reglas' and coalesce(p_desde, 0) = 0 then (select coalesce(jsonb_agg(j.juego order by j.n desc, j.juego), '[]'::jsonb) from (select juego, count(*) as n from public.lt_comunidad where tipo = 'reglas' and not oculto group by juego order by n desc limit 30) j) end,
    'admin', (select admin from yo))
$$;

create or replace function public.lt_com_ver(p_id bigint) returns jsonb
language sql stable security definer set search_path = '' as $$
  select jsonb_build_object('id', c.id, 'autor', c.autor, 'tipo', c.tipo, 'nombre', c.nombre, 'desc', c.descripcion, 'juego', c.juego, 'likes', c.likes, 'copias', c.copias, 'at', c.at, 'codigo', c.codigo, 'mio', c.uid = (select auth.uid()),
    'gusta', exists (select 1 from public.lt_comunidad_votos v where v.id = c.id and v.uid = (select auth.uid()) and v.que = 'like'))
  from public.lt_comunidad c where c.id = p_id and (not c.oculto or c.uid = (select auth.uid()) or public.lt_com_es_admin())
$$;

create or replace function public.lt_com_publica(p_tipo text, p_autor text, p_nombre text, p_desc text, p_juego text, p_reglas int, p_codigo text) returns jsonb
language plpgsql security definer set search_path = '' as $$
declare u uuid := (select auth.uid()); nuevo bigint;
begin
  if u is null then raise exception 'Inicia sesión para publicar'; end if;
  perform pg_advisory_xact_lock(hashtext('lt_com:' || u::text));
  if (select count(*) from public.lt_comunidad where uid = u) >= 30 then raise exception 'Ya tienes 30 publicados. Quita alguno antes.'; end if;
  if (select count(*) from public.lt_comunidad where uid = u and at > now() - interval '1 day') >= 10 then raise exception 'Solo se pueden publicar 10 al día'; end if;
  if lower(p_autor) ~ 'n[i1!]ghtkr[o0]n[zs]|livet[o0]k' and not public.lt_com_es_admin() then raise exception 'Ese nombre está reservado'; end if;
  if exists (select 1 from public.lt_comunidad where codigo = p_codigo) then raise exception 'Eso ya está publicado'; end if;
  insert into public.lt_comunidad (uid, autor, tipo, nombre, descripcion, juego, reglas, codigo)
    values (u, btrim(p_autor), p_tipo, btrim(p_nombre), btrim(p_desc), btrim(p_juego), least(greatest(coalesce(p_reglas, 0), 0), 150), p_codigo) returning id into nuevo;
  return jsonb_build_object('ok', true, 'id', nuevo);
exception when check_violation then raise exception 'Revisa el nombre y la descripción';
end $$;

-- Los contadores salen siempre de los votos: una persona, un voto.
create or replace function public.lt_com_vota(p_id bigint, p_que text, p_si boolean, p_nota text default null) returns jsonb
language plpgsql security definer set search_path = '' as $$
declare u uuid := (select auth.uid()); r record;
begin
  if u is null then raise exception 'Inicia sesión para hacer esto'; end if;
  perform 1 from public.lt_comunidad where id = p_id and not oculto for update;
  if not found then raise exception 'Eso ya no está publicado'; end if;
  if p_si then insert into public.lt_comunidad_votos (id, uid, que, nota) values (p_id, u, p_que, left(p_nota, 200)) on conflict do nothing;
  else delete from public.lt_comunidad_votos where id = p_id and uid = u and que = p_que; end if;
  update public.lt_comunidad c set
    likes  = (select count(*) from public.lt_comunidad_votos v where v.id = c.id and v.que = 'like'),
    copias = (select count(*) from public.lt_comunidad_votos v where v.id = c.id and v.que = 'copia'),
    oculto = not c.revisado and (select count(*) from public.lt_comunidad_votos v where v.id = c.id and v.que = 'aviso') >= 5
    where c.id = p_id returning c.likes, c.copias into r;
  return jsonb_build_object('ok', true, 'likes', r.likes, 'copias', r.copias, 'gusta', p_que = 'like' and p_si);
end $$;
create or replace function public.lt_com_gusta(p_id bigint, p_si boolean default true) returns jsonb language sql security definer set search_path = '' as $$ select public.lt_com_vota(p_id, 'like', coalesce(p_si, true)) $$;
create or replace function public.lt_com_copia(p_id bigint) returns jsonb language sql security definer set search_path = '' as $$ select public.lt_com_vota(p_id, 'copia', true) $$;
create or replace function public.lt_com_reporta(p_id bigint, p_motivo text default null) returns jsonb language sql security definer set search_path = '' as $$ select public.lt_com_vota(p_id, 'aviso', true, p_motivo) $$;

create or replace function public.lt_com_quita(p_id bigint) returns jsonb
language plpgsql security definer set search_path = '' as $$
begin
  delete from public.lt_comunidad where id = p_id and (uid = (select auth.uid()) or public.lt_com_es_admin());
  if not found then raise exception 'Solo puede quitarlo quien lo publicó'; end if;
  return jsonb_build_object('ok', true);
end $$;
create or replace function public.lt_com_oculta(p_id bigint, p_si boolean default true) returns jsonb
language plpgsql security definer set search_path = '' as $$
begin
  if not public.lt_com_es_admin() then raise exception 'Solo la cuenta del creador puede hacer esto'; end if;
  update public.lt_comunidad set oculto = p_si, revisado = not p_si where id = p_id;
  return jsonb_build_object('ok', true);
end $$;

revoke all on function public.lt_com_es_admin(), public.lt_com_vota(bigint, text, boolean, text) from public, anon, authenticated;
revoke all on function public.lt_com_lista(text, text, text, text, int), public.lt_com_ver(bigint), public.lt_com_publica(text, text, text, text, text, int, text), public.lt_com_gusta(bigint, boolean), public.lt_com_copia(bigint),
  public.lt_com_reporta(bigint, text), public.lt_com_quita(bigint), public.lt_com_oculta(bigint, boolean) from public, anon, authenticated;
grant execute on function public.lt_com_lista(text, text, text, text, int), public.lt_com_ver(bigint) to anon, authenticated;
grant execute on function public.lt_com_publica(text, text, text, text, text, int, text), public.lt_com_gusta(bigint, boolean), public.lt_com_copia(bigint), public.lt_com_reporta(bigint, text), public.lt_com_quita(bigint), public.lt_com_oculta(bigint, boolean) to authenticated;
