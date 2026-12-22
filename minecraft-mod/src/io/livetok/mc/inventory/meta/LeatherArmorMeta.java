package io.livetok.mc.inventory.meta;
public final class LeatherArmorMeta extends ItemMeta { LeatherArmorMeta(net.minecraft.world.item.ItemStack h) { super(h); } public void setColor(io.livetok.mc.Color c) { h.set(net.minecraft.core.component.DataComponents.DYED_COLOR, new net.minecraft.world.item.component.DyedItemColor(c.asRGB())); } }
