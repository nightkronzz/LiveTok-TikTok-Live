package io.livetok.mod;
import java.nio.file.*;
import io.livetok.mc.*;
import io.livetok.mc.entity.Player;
import net.minecraft.nbt.*;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.item.ItemStack;
/** Lo que el jugador llevaba antes de entrar en un modo: sitio, objetos, experiencia, vida y modo de juego. */
public final class Ficha {
    private Ficha() {}
    private static CompoundTag lee(Path f) throws Exception { return NbtIo.readCompressed(f, NbtAccounter.unlimitedHeap()); }
    public static void guarda(Player p, Location l, Path f) throws Exception {
        ServerPlayer h = p.jug(); var ops = Bukkit.S.registryAccess().createSerializationContext(NbtOps.INSTANCE); CompoundTag y = new CompoundTag();
        y.putString("mundo", l.getWorld().getName()); y.putDouble("x", l.getX()); y.putDouble("y", l.getY()); y.putDouble("z", l.getZ()); y.putFloat("yaw", l.getYaw()); y.putFloat("pitch", l.getPitch()); y.putString("modo", p.getGameMode().name());
        CompoundTag inv = new CompoundTag(); var v = h.getInventory(); for (int i = 0; i < v.getContainerSize(); i++) if (!v.getItem(i).isEmpty()) inv.store("" + i, ItemStack.CODEC, ops, v.getItem(i)); y.put("inv", inv);
        y.putInt("nivel", p.getLevel()); y.putFloat("exp", p.getExp()); y.putInt("comida", p.getFoodLevel()); y.putFloat("vida", (float) p.getHealth());
        Files.createDirectories(f.getParent()); Path t = f.resolveSibling(f.getFileName() + ".tmp"); NbtIo.writeCompressed(y, t); Files.move(t, f, StandardCopyOption.REPLACE_EXISTING);
    }
    public static Location lugar(Path f) throws Exception { CompoundTag y = lee(f); World w = Bukkit.getWorld(y.getStringOr("mundo", "")); if (w == null) return Bukkit.getWorlds().get(0).getSpawnLocation(); return new Location(w, y.getDoubleOr("x", 0), y.getDoubleOr("y", 100), y.getDoubleOr("z", 0), y.getFloatOr("yaw", 0), y.getFloatOr("pitch", 0)); }
    public static void devuelve(Player p, Path f) throws Exception {
        CompoundTag y = lee(f); var ops = Bukkit.S.registryAccess().createSerializationContext(NbtOps.INSTANCE); var v = p.jug().getInventory(); v.clearContent(); CompoundTag inv = y.getCompoundOrEmpty("inv");
        for (int i = 0; i < v.getContainerSize(); i++) { var it = inv.read("" + i, ItemStack.CODEC, ops); if (it.isPresent()) v.setItem(i, it.get()); }
        try { p.setGameMode(GameMode.valueOf(y.getStringOr("modo", "SURVIVAL"))); } catch (Exception e) { p.setGameMode(GameMode.SURVIVAL); }
        p.setLevel(y.getIntOr("nivel", 0)); p.setExp(y.getFloatOr("exp", 0)); p.setFoodLevel(y.getIntOr("comida", 20)); p.setHealth(Math.max(1, Math.min(20, y.getFloatOr("vida", 20)))); p.updateInventory();
    }
}
