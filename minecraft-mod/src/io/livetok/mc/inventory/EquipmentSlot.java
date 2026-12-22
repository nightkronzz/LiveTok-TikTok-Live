package io.livetok.mc.inventory;
public enum EquipmentSlot { HAND, OFF_HAND; public static EquipmentSlot de(net.minecraft.world.InteractionHand h) { return h == net.minecraft.world.InteractionHand.MAIN_HAND ? HAND : OFF_HAND; } }
