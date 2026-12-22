package io.livetok.mc.entity;
public class ItemDisplay extends Display { ItemDisplay(net.minecraft.world.entity.Entity h) { super(h); } public void setItemStack(io.livetok.mc.inventory.ItemStack i) { ((net.minecraft.world.entity.Display.ItemDisplay) h).setItemStack(i.h.copy()); } }
