package io.livetok.mc.entity;
public class Animals extends Mob implements Ageable { Animals(net.minecraft.world.entity.Entity h) { super(h); } public void setAdult() { ((net.minecraft.world.entity.AgeableMob) h).setBaby(false); } public void setBaby() { ((net.minecraft.world.entity.AgeableMob) h).setBaby(true); } }
