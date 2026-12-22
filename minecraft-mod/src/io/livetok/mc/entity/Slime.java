package io.livetok.mc.entity;
public class Slime extends Mob { Slime(net.minecraft.world.entity.Entity h) { super(h); } public void setSize(int n) { ((net.minecraft.world.entity.monster.cubemob.AbstractCubeMob) h).setSize(n, true); } }
