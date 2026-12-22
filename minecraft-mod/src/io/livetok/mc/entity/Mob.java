package io.livetok.mc.entity;
import io.livetok.mc.Location;
public class Mob extends LivingEntity { Mob(net.minecraft.world.entity.Entity h) { super(h); } public net.minecraft.world.entity.Mob m() { return (net.minecraft.world.entity.Mob) h; }
    public LivingEntity getTarget() { return (LivingEntity) Entity.de(m().getTarget()); } public void setTarget(LivingEntity e) { m().setTarget(e == null ? null : e.v()); } public void setAware(boolean b) { m().setNoAi(!b); }
    public Pathfinder getPathfinder() { return new Pathfinder(m()); }
    public static final class Pathfinder { private final net.minecraft.world.entity.Mob m; Pathfinder(net.minecraft.world.entity.Mob m) { this.m = m; } public boolean moveTo(Location l, double v) { return m.getNavigation().moveTo(l.getX(), l.getY(), l.getZ(), v); } public boolean moveTo(LivingEntity e, double v) { return m.getNavigation().moveTo(e.h, v); } public void stopPathfinding() { m.getNavigation().stop(); } }
}
