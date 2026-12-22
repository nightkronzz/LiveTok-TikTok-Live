package io.livetok.mc.inventory.meta;
import java.util.*; import net.minecraft.core.component.DataComponents; import net.minecraft.world.item.component.*;
public final class FireworkMeta extends ItemMeta { FireworkMeta(net.minecraft.world.item.ItemStack h) { super(h); } private Fireworks f() { return h.getOrDefault(DataComponents.FIREWORKS, new Fireworks(1, List.of())); }
    public void addEffect(io.livetok.mc.FireworkEffect e) { List<FireworkExplosion> l = new ArrayList<>(f().explosions()); l.add(e.e); h.set(DataComponents.FIREWORKS, new Fireworks(f().flightDuration(), l)); } public void setPower(int p) { h.set(DataComponents.FIREWORKS, new Fireworks(p, f().explosions())); } }
