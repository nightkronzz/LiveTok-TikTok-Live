package io.livetok.mc.entity;
public class Wither extends Mob implements Boss { Wither(net.minecraft.world.entity.Entity h) { super(h); } public io.livetok.mc.boss.BossBar getBossBar() { return new io.livetok.mc.boss.BossBar(((net.minecraft.world.entity.boss.wither.WitherBoss) h).bossEvent); } }
