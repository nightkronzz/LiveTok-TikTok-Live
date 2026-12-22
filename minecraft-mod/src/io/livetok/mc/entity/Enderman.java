package io.livetok.mc.entity;
public class Enderman extends Mob { Enderman(net.minecraft.world.entity.Entity h) { super(h); } public void setCarriedBlock(io.livetok.mc.block.data.BlockData b) { ((net.minecraft.world.entity.monster.Enderman) h).setCarriedBlock(b == null ? null : b.s); } }
