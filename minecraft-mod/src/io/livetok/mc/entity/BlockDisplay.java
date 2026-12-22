package io.livetok.mc.entity;
public class BlockDisplay extends Display { BlockDisplay(net.minecraft.world.entity.Entity h) { super(h); } public void setBlock(io.livetok.mc.block.data.BlockData b) { ((net.minecraft.world.entity.Display.BlockDisplay) h).setBlockState(b.s); } }
