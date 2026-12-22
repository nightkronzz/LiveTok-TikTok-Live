package io.livetok.mc.event.entity;
import io.livetok.mc.entity.*; import io.livetok.mc.block.Block;
public final class ProjectileHitEvent extends EntityEvent { private final Entity q; private final Block b; public ProjectileHitEvent(Projectile p, Entity q, Block b) { super(p); this.q = q; this.b = b; } @Override public Projectile getEntity() { return (Projectile) e; } public Entity getHitEntity() { return q; } public Block getHitBlock() { return b; } }
