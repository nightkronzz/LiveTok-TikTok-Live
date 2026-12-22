package io.livetok.mc.inventory;
import java.util.*;
import io.livetok.mc.Material;
import io.livetok.mc.enchantments.Enchantment;
import io.livetok.mc.inventory.meta.ItemMeta;
public final class ItemStack implements Cloneable {
    public final net.minecraft.world.item.ItemStack h; private boolean fantasma;
    public ItemStack(net.minecraft.world.item.ItemStack h) { this.h = h; }
    public ItemStack(Material m) { this(m, 1); } public ItemStack(Material m, int n) { this(m.i == null ? net.minecraft.world.item.ItemStack.EMPTY.copy() : new net.minecraft.world.item.ItemStack(m.i, n)); }
    public Material getType() { return h.isEmpty() ? Material.AIR : Material.de(h.getItem()); }
    public int getAmount() { return h.getCount(); } public void setAmount(int n) { h.setCount(n); }
    public void addUnsafeEnchantment(Enchantment e, int n) { h.enchant(e.h, n); }
    public Map<Enchantment, Integer> getEnchantments() { Map<Enchantment, Integer> m = new HashMap<>(); for (var e : h.getEnchantments().entrySet()) m.put(Enchantment.de(e.getKey()), e.getIntValue()); return m; }
    public void addUnsafeEnchantments(Map<Enchantment, Integer> m) { m.forEach(this::addUnsafeEnchantment); }
    public ItemMeta getItemMeta() { return h.isEmpty() ? null : ItemMeta.de(this); } public boolean setItemMeta(ItemMeta m) { return true; }
    public boolean hasItemMeta() { return !h.isEmpty(); }
    @Override public ItemStack clone() { return new ItemStack(h.copy()); }
}
