package io.livetok.mc.entity;
public class Wolf extends Animals { Wolf(net.minecraft.world.entity.Entity h) { super(h); } public void setTamed(boolean b) { ((net.minecraft.world.entity.animal.wolf.Wolf) h).setTame(b, true); } public void setOwner(Player p) { ((net.minecraft.world.entity.animal.wolf.Wolf) h).setOwner(p.jug()); } }
