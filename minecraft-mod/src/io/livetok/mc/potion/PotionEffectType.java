package io.livetok.mc.potion;
import net.minecraft.core.Holder; import net.minecraft.world.effect.MobEffect;
public final class PotionEffectType { public final Holder<MobEffect> h; public PotionEffectType(Holder<MobEffect> h) { this.h = h; }
    public static PotionEffectType getByName(String n) { var id = net.minecraft.resources.Identifier.tryParse(n.toLowerCase(java.util.Locale.ROOT)); return id == null ? null : net.minecraft.core.registries.BuiltInRegistries.MOB_EFFECT.get(id).map(PotionEffectType::new).orElse(null); }
    @Override public boolean equals(Object o) { return o instanceof PotionEffectType p && p.h.equals(h); } @Override public int hashCode() { return h.hashCode(); } }
