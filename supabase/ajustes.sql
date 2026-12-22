-- LiveTok · tabla de ajustes en la nube (pegar en Supabase → SQL Editor → Run).
-- Cada usuario solo puede leer, crear, cambiar y borrar SU propia fila (Row Level Security).

create table if not exists public.user_settings (
  user_id     uuid primary key references auth.users (id) on delete cascade,
  data        jsonb not null,
  device      text check (char_length(device) <= 60),
  app_version text check (char_length(app_version) <= 20),
  updated_at  timestamptz not null default now(),
  -- Límite de tamaño (~1,5 MB) para que nadie llene la base de datos.
  constraint data_size check (pg_column_size(data) <= 1600000),
  constraint data_is_object check (jsonb_typeof(data) = 'object')
);

alter table public.user_settings enable row level security;
alter table public.user_settings force row level security;

drop policy if exists "leer lo mio"   on public.user_settings;
drop policy if exists "crear lo mio"  on public.user_settings;
drop policy if exists "cambiar lo mio" on public.user_settings;
drop policy if exists "borrar lo mio" on public.user_settings;

create policy "leer lo mio"    on public.user_settings for select to authenticated using ((select auth.uid()) = user_id);
create policy "crear lo mio"   on public.user_settings for insert to authenticated with check ((select auth.uid()) = user_id);
create policy "cambiar lo mio" on public.user_settings for update to authenticated using ((select auth.uid()) = user_id) with check ((select auth.uid()) = user_id);
create policy "borrar lo mio"  on public.user_settings for delete to authenticated using ((select auth.uid()) = user_id);

-- Los visitantes sin sesión (anon) no tienen ningún permiso sobre la tabla.
revoke all on public.user_settings from anon;
grant select, insert, update, delete on public.user_settings to authenticated;

-- La fecha la pone siempre el servidor (no se puede falsificar desde la app).
create or replace function public.user_settings_touch() returns trigger
language plpgsql security invoker set search_path = '' as $$
begin new.updated_at := now(); return new; end $$;

drop trigger if exists user_settings_touch on public.user_settings;
create trigger user_settings_touch before insert or update on public.user_settings
for each row execute function public.user_settings_touch();
