package io.livetok.modos;
import io.livetok.mc.Material;
import io.livetok.mc.attribute.Attribute;
import io.livetok.mc.enchantments.Enchantment;
import io.livetok.mc.entity.EntityType;
/** Búsqueda por nombre de lo que en otras versiones se llamaba distinto. */
final class Compat {
    private Compat() {}
    static Object staticField(Class<?> c, String n) { if (c == Attribute.class) return Attribute.busca(n); return null; }
    static Enchantment enchant(String... ns) { for (String n : ns) { Enchantment e = Enchantment.busca(n); if (e != null) return e; } return null; }
    static Material mat(String... ns) { for (String n : ns) { Material m = Material.matchMaterial(n); if (m != null) return m; } return null; }
    static EntityType entity(String... ns) { for (String n : ns) try { return EntityType.valueOf(n); } catch (IllegalArgumentException e) { /* otro nombre */ } return null; }
}
