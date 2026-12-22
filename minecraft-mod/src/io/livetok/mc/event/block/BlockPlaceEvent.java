package io.livetok.mc.event.block;
public final class BlockPlaceEvent extends BlockEvent { private final io.livetok.mc.entity.Player p; public BlockPlaceEvent(io.livetok.mc.block.Block b, io.livetok.mc.entity.Player p) { super(b); this.p = p; } public io.livetok.mc.entity.Player getPlayer() { return p; } }
