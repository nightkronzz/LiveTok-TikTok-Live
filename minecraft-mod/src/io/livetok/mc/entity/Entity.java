package io.livetok.mc.entity;
import java.util.*; import io.livetok.mc.*; import io.livetok.mc.text.Component; import io.livetok.mc.util.Vector;
import net.minecraft.world.phys.Vec3; import net.minecraft.server.level.ServerLevel;
/** Envoltorio de una criatura u objeto del juego. Siempre hay uno solo por entidad. */
public class Entity {
    public net.minecraft.world.entity.Entity h; Entity(net.minecraft.world.entity.Entity h) { this.h = h; }
    public static Entity de(net.minecraft.world.entity.Entity e) {
        if (e == null) return null; if (e instanceof net.minecraft.server.level.ServerPlayer p) return Bukkit.jugador(p);
        io.livetok.mod.Capa c = (io.livetok.mod.Capa) e; Entity w = (Entity) c.livetok$capa(); if (w == null) c.livetok$capa(w = Fabrica.crea(e)); return w;
    }
    public World getWorld() { return h.level() instanceof ServerLevel l ? Bukkit.mundo(l) : null; }
    public Location getLocation() { return new Location(getWorld(), h.getX(), h.getY(), h.getZ(), h.getYRot(), h.getXRot()); }
    public EntityType getType() { return EntityType.de(h.getType()); } public UUID getUniqueId() { return h.getUUID(); } public int getEntityId() { return h.getId(); }
    public Vector getVelocity() { Vec3 v = h.getDeltaMovement(); return new Vector(v.x, v.y, v.z); }
    public void setVelocity(Vector v) { h.setDeltaMovement(v.getX(), v.getY(), v.getZ()); h.markHurt(); }
    public boolean isDead() { return h.isRemoved() || !h.isAlive(); } public boolean isValid() { return !h.isRemoved() && h.isAlive(); } public boolean isOnGround() { return h.onGround(); } public boolean isInWater() { return h.isInWater(); }
    public void remove() { h.discard(); }
    public boolean teleport(Location l) {
        ServerLevel n = l.getWorld().h; if (h.isPassenger()) h.stopRiding(); if (h.level() != n) { var e = h.teleport(new net.minecraft.world.level.portal.TeleportTransition(n, new Vec3(l.getX(), l.getY(), l.getZ()), Vec3.ZERO, l.getYaw(), l.getPitch(), net.minecraft.world.level.portal.TeleportTransition.DO_NOTHING)); if (e != null && e != h) { h = e; ((io.livetok.mod.Capa) e).livetok$capa(this); } return e != null; }
        h.snapTo(l.getX(), l.getY(), l.getZ(), l.getYaw(), l.getPitch()); h.setYHeadRot(l.getYaw()); if (h instanceof net.minecraft.world.entity.LivingEntity v) v.setYBodyRot(l.getYaw()); return true;
    }
    public void addScoreboardTag(String s) { h.addTag(s); } public Set<String> getScoreboardTags() { return h.entityTags(); }
    public void customName(Component c) { h.setCustomName(c == null ? null : c.h); } public Component customName() { var c = h.getCustomName(); return c == null ? null : new Component(c); } public void setCustomName(String s) { h.setCustomName(s == null ? null : ChatColor.texto(s)); } public void setCustomNameVisible(boolean b) { h.setCustomNameVisible(b); }
    public void setFallDistance(float f) { h.fallDistance = f; } public void setPersistent(boolean b) { ((io.livetok.mod.Capa) h).livetok$efimera(!b); if (b && h instanceof net.minecraft.world.entity.Mob m) m.setPersistenceRequired(); } public void setGravity(boolean b) { h.setNoGravity(!b); } public void setGlowing(boolean b) { h.setGlowingTag(b); } public void setInvulnerable(boolean b) { h.setPermanentlyInvulnerable(b); } public void setSilent(boolean b) { h.setSilent(b); }
    public void setFireTicks(int t) { h.setRemainingFireTicks(t); if (t <= 0) h.clearFire(); } public void setFreezeTicks(int t) { h.setTicksFrozen(t); } public void lockFreezeTicks(boolean b) {}
    public boolean addPassenger(Entity e) { return e.h.startRiding(h, true, true); } public boolean eject() { boolean b = h.isVehicle(); h.ejectPassengers(); return b; } public boolean leaveVehicle() { boolean b = h.isPassenger(); h.stopRiding(); return b; } public Entity getVehicle() { return de(h.getVehicle()); } public List<Entity> getPassengers() { List<Entity> l = new ArrayList<>(); for (var e : h.getPassengers()) l.add(de(e)); return l; } public boolean isInsideVehicle() { return h.isPassenger(); }
    public double getHeight() { return h.getBbHeight(); }
    public void playEffect(EntityEffect e) { if (h.level() instanceof ServerLevel l) l.getChunkSource().sendToTrackingPlayersAndSelf(h, new net.minecraft.network.protocol.game.ClientboundHurtAnimationPacket(h.getId(), 0)); }
    @Override public int hashCode() { return h.getUUID().hashCode(); } @Override public boolean equals(Object o) { return o instanceof Entity e && e.h.getUUID().equals(h.getUUID()); }
}
