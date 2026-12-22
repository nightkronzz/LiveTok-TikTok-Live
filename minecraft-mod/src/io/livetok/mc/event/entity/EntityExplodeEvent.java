package io.livetok.mc.event.entity;
import java.util.*; import io.livetok.mc.*;
public final class EntityExplodeEvent extends EntityEvent { private final Location l; public boolean sinBloques; public EntityExplodeEvent(io.livetok.mc.entity.Entity e, Location l) { super(e); this.l = l; } public Location getLocation() { return l; } public List<io.livetok.mc.block.Block> blockList() { return new ArrayList<>() { @Override public void clear() { sinBloques = true; } }; } public void setYield(float f) {} }
