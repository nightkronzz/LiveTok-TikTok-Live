package io.livetok.mc.block;
public final class Chest extends BlockState { private final net.minecraft.world.level.block.entity.ChestBlockEntity c; Chest(Block b, net.minecraft.world.level.block.entity.ChestBlockEntity c) { super(b); this.c = c; }
    public io.livetok.mc.inventory.Inventory getInventory() { return new io.livetok.mc.inventory.Inventory(c); } }
