package io.livetok.mc.entity;
public class Hanging extends Entity { Hanging(net.minecraft.world.entity.Entity h) { super(h); } public boolean setFacingDirection(io.livetok.mc.block.BlockFace f, boolean forzado) { ((net.minecraft.world.entity.decoration.HangingEntity) h).setDirection(f.d); return true; } }
