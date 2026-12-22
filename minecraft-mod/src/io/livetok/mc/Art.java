package io.livetok.mc;
import net.minecraft.core.Holder; import net.minecraft.world.entity.decoration.painting.PaintingVariant;
public final class Art { public final Holder<PaintingVariant> h; private Art(Holder<PaintingVariant> h) { this.h = h; } public int getBlockWidth() { return h.value().width(); } public int getBlockHeight() { return h.value().height(); }
    public static Art getByName(String n) { return Bukkit.S.registryAccess().lookupOrThrow(net.minecraft.core.registries.Registries.PAINTING_VARIANT).get(net.minecraft.resources.Identifier.withDefaultNamespace(n.toLowerCase(java.util.Locale.ROOT))).map(Art::new).orElse(null); } }
