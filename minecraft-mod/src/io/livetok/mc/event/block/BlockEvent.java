package io.livetok.mc.event.block;
public class BlockEvent extends io.livetok.mc.event.Event { protected final io.livetok.mc.block.Block b; BlockEvent(io.livetok.mc.block.Block b) { this.b = b; } public io.livetok.mc.block.Block getBlock() { return b; } }
