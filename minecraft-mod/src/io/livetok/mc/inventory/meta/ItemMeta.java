package io.livetok.mc.inventory.meta;
import io.livetok.mc.inventory.*; import io.livetok.mc.text.Component; import net.minecraft.core.component.DataComponents; import net.minecraft.world.item.component.TooltipDisplay;
/** Vista directa sobre los datos del objeto. */
public class ItemMeta {
    protected final net.minecraft.world.item.ItemStack h; ItemMeta(net.minecraft.world.item.ItemStack h) { this.h = h; }
    public static ItemMeta de(ItemStack i) { var x = i.h; return x.is(q -> q.value() == net.minecraft.world.item.Items.FIREWORK_ROCKET) ? new FireworkMeta(x) : i.getType().id.startsWith("leather_") ? new LeatherArmorMeta(x) : new ItemMeta(x); }
    public net.minecraft.world.item.ItemStack pila() { return h; }
    public void displayName(Component c) { h.set(DataComponents.CUSTOM_NAME, c.h); } public boolean hasDisplayName() { return h.has(DataComponents.CUSTOM_NAME); } public Component displayName() { var c = h.get(DataComponents.CUSTOM_NAME); return c == null ? null : new Component(c); }
    public void setUnbreakable(boolean b) { if (b) h.set(DataComponents.UNBREAKABLE, net.minecraft.util.Unit.INSTANCE); else h.remove(DataComponents.UNBREAKABLE); } public boolean isUnbreakable() { return h.has(DataComponents.UNBREAKABLE); }
    public void addItemFlags(ItemFlag... f) { TooltipDisplay t = h.getOrDefault(DataComponents.TOOLTIP_DISPLAY, TooltipDisplay.DEFAULT); for (ItemFlag q : f) t = t.withHidden(q == ItemFlag.HIDE_UNBREAKABLE ? DataComponents.UNBREAKABLE : q == ItemFlag.HIDE_ENCHANTS ? DataComponents.ENCHANTMENTS : DataComponents.ATTRIBUTE_MODIFIERS, true); h.set(DataComponents.TOOLTIP_DISPLAY, t); }
}
