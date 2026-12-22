package io.livetok.mc.scheduler;
import java.util.*;
/** Tareas del servidor, siempre en su hilo principal. */
public final class BukkitScheduler {
    private final List<BukkitTask> l = new ArrayList<>(); private long t;
    public void limpia() { l.clear(); t = 0; }
    private BukkitTask mete(BukkitTask b) { l.add(b); return b; }
    public BukkitTask runTask(Object p, Runnable r) { return runTaskLater(p, r, 0); }
    public BukkitTask runTaskLater(Object p, Runnable r, long d) { return mete(new BukkitTask(r, t + Math.max(1, d), -1)); }
    public BukkitTask runTaskTimer(Object p, Runnable r, long d, long c) { return mete(new BukkitTask(r, t + Math.max(1, d), Math.max(1, c))); }
    public void late() {
        t++; for (int i = 0, n = l.size(); i < n; i++) { BukkitTask b = l.get(i); if (b.fuera || b.en > t) continue; if (b.cada < 0) b.fuera = true; else b.en = t + b.cada; try { b.r.run(); } catch (Throwable e) { io.livetok.mod.LiveTok.LOG.warn("Tarea", e); } }
        l.removeIf(b -> b.fuera);
    }
}
