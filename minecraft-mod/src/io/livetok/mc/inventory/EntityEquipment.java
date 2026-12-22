package io.livetok.mc.inventory;
import net.minecraft.world.entity.EquipmentSlot;
public final class EntityEquipment { private final net.minecraft.world.entity.LivingEntity e; public EntityEquipment(net.minecraft.world.entity.LivingEntity e) { this.e = e; }
    private void p(EquipmentSlot s, ItemStack i) { e.setItemSlot(s, i == null ? net.minecraft.world.item.ItemStack.EMPTY : i.h.copy()); if (e instanceof net.minecraft.world.entity.Mob m) m.setDropChance(s, 0); }
    public void setHelmet(ItemStack i) { p(EquipmentSlot.HEAD, i); } public void setChestplate(ItemStack i) { p(EquipmentSlot.CHEST, i); } public void setLeggings(ItemStack i) { p(EquipmentSlot.LEGS, i); } public void setBoots(ItemStack i) { p(EquipmentSlot.FEET, i); } public void setItemInMainHand(ItemStack i) { p(EquipmentSlot.MAINHAND, i); } public void setItemInOffHand(ItemStack i) { p(EquipmentSlot.OFFHAND, i); }
    public ItemStack getItemInMainHand() { return new ItemStack(e.getMainHandItem()); } public void clear() { for (EquipmentSlot s : new EquipmentSlot[] { EquipmentSlot.HEAD, EquipmentSlot.CHEST, EquipmentSlot.LEGS, EquipmentSlot.FEET, EquipmentSlot.MAINHAND, EquipmentSlot.OFFHAND }) p(s, null); } }
