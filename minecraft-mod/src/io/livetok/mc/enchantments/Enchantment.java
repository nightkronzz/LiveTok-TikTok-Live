package io.livetok.mc.enchantments;
import net.minecraft.core.Holder;
public final class Enchantment { public final Holder<net.minecraft.world.item.enchantment.Enchantment> h; private Enchantment(Holder<net.minecraft.world.item.enchantment.Enchantment> h) { this.h = h; }
    public static Enchantment de(Holder<net.minecraft.world.item.enchantment.Enchantment> h) { return new Enchantment(h); }
    public static Enchantment busca(String n) { var id = net.minecraft.resources.Identifier.tryParse(n.toLowerCase(java.util.Locale.ROOT)); if (id == null) return null; return io.livetok.mc.Bukkit.S.registryAccess().lookupOrThrow(net.minecraft.core.registries.Registries.ENCHANTMENT).get(id).map(Enchantment::new).orElse(null); } }
