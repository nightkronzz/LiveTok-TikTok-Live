package io.livetok.mc.boss;
public final class BossBar { private final net.minecraft.server.level.ServerBossEvent e; public BossBar(net.minecraft.server.level.ServerBossEvent e) { this.e = e; } public void setVisible(boolean b) { e.setVisible(b); } }
