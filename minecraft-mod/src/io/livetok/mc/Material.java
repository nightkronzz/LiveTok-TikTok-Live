package io.livetok.mc;
import java.util.*;
import io.livetok.mc.block.data.BlockData;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.Identifier;
import net.minecraft.world.item.*;
import net.minecraft.world.level.block.*;
/** Tipo de bloque u objeto, buscado por nombre. */
public final class Material {
    private static final Map<String, Material> T = new HashMap<>();
    public final String id; public final Block b; public final Item i;
    private Material(String id, Block b, Item i) { this.id = id; this.b = b; this.i = i; }
    public static Material matchMaterial(String n) {
        if (n == null) return null; String k = n.toLowerCase(Locale.ROOT).replace("minecraft:", ""); if (k.contains("[")) k = k.substring(0, k.indexOf('['));
        Material m = T.get(k); if (m != null) return m; Identifier id = Identifier.tryParse(k); if (id == null) return null;
        Block b = BuiltInRegistries.BLOCK.getOptional(id).orElse(null); Item i = BuiltInRegistries.ITEM.getOptional(id).orElse(null); if (b == null && i == null) return null;
        m = new Material(k, b, i); T.put(k, m); return m;
    }
    public static Material de(Block b) { return matchMaterial(clave(BuiltInRegistries.BLOCK.getKey(b))); }
    public static Material de(Item i) { return matchMaterial(clave(BuiltInRegistries.ITEM.getKey(i))); }
    private static String clave(Identifier i) { return i.getNamespace().equals("minecraft") ? i.getPath() : i.toString(); }
    private static Material m(String s) { return matchMaterial(s); }
    public static final Material AIR = m("air"), BARRIER = m("barrier"), BEDROCK = m("bedrock"), CARVED_PUMPKIN = m("carved_pumpkin"), COBWEB = m("cobweb"), DARK_OAK_LOG = m("dark_oak_log"), DECORATED_POT = m("decorated_pot"), EMERALD_ORE = m("emerald_ore"), LANTERN = m("lantern"), MAGMA_BLOCK = m("magma_block"), OAK_PLANKS = m("oak_planks"), STONE = m("stone"), TARGET = m("target"), WATER = m("water"), WATER_BUCKET = m("water_bucket"), TNT = m("tnt"), DIRT = m("dirt"), GRASS_BLOCK = m("grass_block"), SAND = m("sand"), LAVA = m("lava"), ICE = m("ice"), GLASS = m("glass"), FIRE = m("fire"), OBSIDIAN = m("obsidian"), CHEST = m("chest"), GOLD_BLOCK = m("gold_block"), DIAMOND_BLOCK = m("diamond_block"), SNOW_BLOCK = m("snow_block"), MOSS_BLOCK = m("moss_block");
    public String name() { return id.toUpperCase(Locale.ROOT); } @Override public String toString() { return name(); }
    public boolean isBlock() { return b != null; }
    public boolean isAir() { return b != null && b.defaultBlockState().isAir(); }
    public boolean isSolid() { return b != null && b.defaultBlockState().isSolid(); }
    public boolean isOccluding() { return b != null && b.defaultBlockState().canOcclude(); }
    public float getHardness() { return b == null ? 0 : b.defaultDestroyTime(); }
    public BlockData createBlockData() { return BlockData.de((b == null ? Blocks.STONE : b).defaultBlockState()); }
}
