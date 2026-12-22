package io.livetok.mc.event.entity;
public final class EntityChangeBlockEvent extends EntityEvent { private final io.livetok.mc.block.Block b; public EntityChangeBlockEvent(io.livetok.mc.entity.Entity e, io.livetok.mc.block.Block b) { super(e); this.b = b; } public io.livetok.mc.block.Block getBlock() { return b; } }
