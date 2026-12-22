package io.livetok.mc.scheduler;
public final class BukkitTask { final Runnable r; long en; final long cada; boolean fuera; BukkitTask(Runnable r, long en, long cada) { this.r = r; this.en = en; this.cada = cada; } public void cancel() { fuera = true; } public boolean isCancelled() { return fuera; } }
