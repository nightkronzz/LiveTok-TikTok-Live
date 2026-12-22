package io.livetok.mc.event.player;
public class PlayerEvent extends io.livetok.mc.event.Event { protected final io.livetok.mc.entity.Player p; PlayerEvent(io.livetok.mc.entity.Player p) { this.p = p; } public io.livetok.mc.entity.Player getPlayer() { return p; } }
