package io.livetok.mc.entity;
public class Projectile extends Entity { Projectile(net.minecraft.world.entity.Entity h) { super(h); } public Entity getShooter() { return Entity.de(((net.minecraft.world.entity.projectile.Projectile) h).getOwner()); } public void setShooter(Entity e) { ((net.minecraft.world.entity.projectile.Projectile) h).setOwner(e == null ? null : e.h); } }
