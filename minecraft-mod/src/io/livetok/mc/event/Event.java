package io.livetok.mc.event;
import java.lang.reflect.Method; import java.util.*;
public class Event { protected boolean fuera; public void setCancelled(boolean b) { fuera = b; } public boolean isCancelled() { return fuera; }
    private record O(Listener l, Method m, int p) {} private static final Map<Class<?>, List<O>> OYE = new HashMap<>();
    public static void registra(Listener l) { for (Method m : l.getClass().getDeclaredMethods()) { EventHandler h = m.getAnnotation(EventHandler.class); if (h == null || m.getParameterCount() != 1) continue; m.setAccessible(true); List<O> q = OYE.computeIfAbsent(m.getParameterTypes()[0], k -> new ArrayList<>()); q.add(new O(l, m, h.priority().ordinal())); q.sort(Comparator.comparingInt(O::p)); } }
    public static void limpia() { OYE.clear(); }
    public static <E extends Event> E lanza(E e) { for (Class<?> c = e.getClass(); c != Event.class && c != null; c = c.getSuperclass()) { List<O> l = OYE.get(c); if (l != null) for (O o : l) try { o.m.invoke(o.l, e); } catch (Throwable x) { io.livetok.mod.LiveTok.LOG.warn("Evento " + c.getSimpleName(), x.getCause() == null ? x : x.getCause()); } } return e; } }
