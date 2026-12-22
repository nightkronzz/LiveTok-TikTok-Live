package io.livetok.mc.inventory;
import java.util.*; import net.minecraft.world.entity.EquipmentSlot;
public final class PlayerInventory extends Inventory { private final net.minecraft.world.entity.player.Inventory v; private final net.minecraft.world.entity.player.Player p;
    public PlayerInventory(net.minecraft.world.entity.player.Player p) { super(p.getInventory()); v = p.getInventory(); this.p = p; }
    public Map<Integer, ItemStack> addItem(ItemStack... q) { Map<Integer, ItemStack> r = new HashMap<>(); int n = 0; for (ItemStack i : q) { var x = i.h.copy(); int m = Math.max(1, x.getMaxStackSize()); while (x.getCount() > 0) { var t = x.split(Math.min(m, x.getCount())); if (!v.add(t) && !t.isEmpty()) { r.put(n, new ItemStack(t)); break; } } n++; } return r; }
    public int getHeldItemSlot() { return v.getSelectedSlot(); } public ItemStack getItemInMainHand() { return new ItemStack(v.getSelectedItem()); } public void setItemInMainHand(ItemStack i) { pon(EquipmentSlot.MAINHAND, i); } public void setItemInOffHand(ItemStack i) { pon(EquipmentSlot.OFFHAND, i); } public ItemStack getItemInOffHand() { return new ItemStack(p.getItemBySlot(EquipmentSlot.OFFHAND)); }
    private void pon(EquipmentSlot s, ItemStack i) { p.setItemSlot(s, i == null ? net.minecraft.world.item.ItemStack.EMPTY : i.h.copy()); }
    public ItemStack getHelmet() { var h = p.getItemBySlot(EquipmentSlot.HEAD); return h.isEmpty() ? null : new ItemStack(h); } public void setHelmet(ItemStack i) { pon(EquipmentSlot.HEAD, i); } public void setChestplate(ItemStack i) { pon(EquipmentSlot.CHEST, i); } public void setLeggings(ItemStack i) { pon(EquipmentSlot.LEGS, i); } public void setBoots(ItemStack i) { pon(EquipmentSlot.FEET, i); }
    public void setArmorContents(ItemStack[] a) { setBoots(a.length > 0 ? a[0] : null); setLeggings(a.length > 1 ? a[1] : null); setChestplate(a.length > 2 ? a[2] : null); setHelmet(a.length > 3 ? a[3] : null); }
}
