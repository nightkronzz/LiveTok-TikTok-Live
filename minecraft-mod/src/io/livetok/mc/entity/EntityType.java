package io.livetok.mc.entity;
import java.util.*; import net.minecraft.core.registries.BuiltInRegistries;
public final class EntityType { public final net.minecraft.world.entity.EntityType<?> t; private final String id; private static final Map<net.minecraft.world.entity.EntityType<?>, EntityType> T = new IdentityHashMap<>();
    private EntityType(net.minecraft.world.entity.EntityType<?> t) { this.t = t; id = BuiltInRegistries.ENTITY_TYPE.getKey(t).getPath(); }
    public static EntityType de(net.minecraft.world.entity.EntityType<?> t) { return T.computeIfAbsent(t, EntityType::new); }
    public static EntityType valueOf(String n) { var i = net.minecraft.resources.Identifier.tryParse(n.toLowerCase(Locale.ROOT)); var o = i == null ? Optional.<net.minecraft.world.entity.EntityType<?>>empty() : BuiltInRegistries.ENTITY_TYPE.getOptional(i); if (o.isEmpty()) throw new IllegalArgumentException(n); return de(o.get()); }
    public static final EntityType ZOMBIE = valueOf("zombie");
    public String name() { return id.toUpperCase(Locale.ROOT); } @Override public String toString() { return name(); }
    private static final Set<String> NO = Set.of("armor_stand", "mannequin", "player");
    public boolean isAlive() { return !NO.contains(id) && net.minecraft.world.entity.ai.attributes.DefaultAttributes.hasSupplier(t); }
    static final Map<Class<?>, String> C = new HashMap<>();
    static { C.put(BlockDisplay.class, "block_display"); C.put(TextDisplay.class, "text_display"); C.put(ItemDisplay.class, "item_display"); C.put(TNTPrimed.class, "tnt"); C.put(Arrow.class, "arrow"); C.put(ArmorStand.class, "armor_stand"); C.put(Firework.class, "firework_rocket"); C.put(LargeFireball.class, "fireball"); C.put(Fireball.class, "fireball"); C.put(SmallFireball.class, "small_fireball"); C.put(Snowball.class, "snowball"); C.put(Painting.class, "painting"); C.put(Item.class, "item"); C.put(Player.class, "player"); C.put(Minecart.class, "minecart"); }
    public static net.minecraft.world.entity.EntityType<?> de(Class<?> c) { String s = C.get(c); if (s == null) s = c.getSimpleName().replaceAll("([a-z])([A-Z])", "$1_$2").toLowerCase(Locale.ROOT); try { return valueOf(s).t; } catch (IllegalArgumentException e) { return null; } }
}
