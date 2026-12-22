package io.livetok.mc.inventory;
public class Inventory { protected final net.minecraft.world.Container c; public Inventory(net.minecraft.world.Container c) { this.c = c; }
    public void setItem(int i, ItemStack s) { c.setItem(i, s == null ? net.minecraft.world.item.ItemStack.EMPTY : s.h.copy()); } public ItemStack getItem(int i) { var s = c.getItem(i); return s.isEmpty() ? null : new ItemStack(s); } public int getSize() { return c.getContainerSize(); } public void clear() { c.clearContent(); } public boolean isEmpty() { return c.isEmpty(); }
    public ItemStack[] getContents() { ItemStack[] r = new ItemStack[getSize()]; for (int i = 0; i < r.length; i++) r[i] = getItem(i); return r; } }
