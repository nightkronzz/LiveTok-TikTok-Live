package io.livetok.mc.event.entity;
public class EntityEvent extends io.livetok.mc.event.Event { protected final io.livetok.mc.entity.Entity e; EntityEvent(io.livetok.mc.entity.Entity e) { this.e = e; } public io.livetok.mc.entity.Entity getEntity() { return e; } }
