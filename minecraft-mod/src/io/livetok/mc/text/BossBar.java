package io.livetok.mc.text;
import net.minecraft.world.BossEvent;
public final class BossBar { public final net.minecraft.server.level.ServerBossEvent h; private String ult = "";
    public enum Color { PINK, BLUE, RED, GREEN, YELLOW, PURPLE, WHITE } public enum Overlay { PROGRESS }
    private BossBar(Component n, float p, Color c) { h = new net.minecraft.server.level.ServerBossEvent(java.util.UUID.randomUUID(), n.h, BossEvent.BossBarColor.valueOf(c.name()), BossEvent.BossBarOverlay.PROGRESS); h.setProgress(p); }
    public static BossBar bossBar(Component n, float p, Color c, Overlay o) { return new BossBar(n, p, c); }
    public void name(Component c) { String k = c.h.toString(); if (!k.equals(ult)) { ult = k; h.setName(c.h); } } public void progress(float f) { h.setProgress(Math.max(0, Math.min(1, f))); } public void color(Color c) { h.setColor(BossEvent.BossBarColor.valueOf(c.name())); } }
