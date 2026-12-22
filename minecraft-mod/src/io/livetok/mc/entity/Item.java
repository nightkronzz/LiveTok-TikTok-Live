package io.livetok.mc.entity;
public class Item extends Entity { Item(net.minecraft.world.entity.Entity h) { super(h); } public void setPickupDelay(int n) { ((net.minecraft.world.entity.item.ItemEntity) h).setPickUpDelay(n); } public io.livetok.mc.inventory.ItemStack getItemStack() { return new io.livetok.mc.inventory.ItemStack(((net.minecraft.world.entity.item.ItemEntity) h).getItem()); } }
