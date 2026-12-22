package io.livetok.mc.entity;
public class PiglinAbstract extends Mob { PiglinAbstract(net.minecraft.world.entity.Entity h) { super(h); } public void setImmuneToZombification(boolean b) { ((net.minecraft.world.entity.monster.piglin.AbstractPiglin) h).setImmuneToZombification(b); } }
