package io.livetok.mc;
import java.util.*;
import io.livetok.mc.block.data.BlockData;
import io.livetok.mc.entity.Player;
import io.livetok.mc.scheduler.BukkitScheduler;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.*;
import net.minecraft.server.MinecraftServer;
import net.minecraft.server.level.*;
/** Acceso al servidor en marcha. */
public final class Bukkit {
    private Bukkit() {}
    public static MinecraftServer S;
    private static final BukkitScheduler RELOJ = new BukkitScheduler();
    private static final Map<ServerLevel, World> MUNDOS = new IdentityHashMap<>();
    private static final Map<UUID, Player> JUGADORES = new HashMap<>();
    public static void empieza(MinecraftServer s) { S = s; MUNDOS.clear(); JUGADORES.clear(); RELOJ.limpia(); }
    public static World mundo(ServerLevel l) { return l == null ? null : MUNDOS.computeIfAbsent(l, World::new); }
    public static Player jugador(ServerPlayer p) { Player j = JUGADORES.computeIfAbsent(p.getUUID(), k -> new Player(p)); if (j.h != p && !(p.hasDisconnected() && !j.jug().hasDisconnected())) j.h = p; return j; }
    public static void olvida(UUID u) { JUGADORES.remove(u); }
    public static BukkitScheduler getScheduler() { return RELOJ; }
    public static List<World> getWorlds() { List<World> l = new ArrayList<>(); l.add(mundo(S.overworld())); for (ServerLevel x : S.getAllLevels()) if (x != S.overworld()) l.add(mundo(x)); return l; }
    public static World getWorld(String n) { if (n == null || n.isEmpty()) return null; for (World w : getWorlds()) if (w.getName().equals(n) || w.getName().endsWith(":" + n)) return w; return n.equals("world") ? getWorlds().get(0) : null; }
    public static List<Player> getOnlinePlayers() { List<Player> l = new ArrayList<>(); for (ServerPlayer p : S.getPlayerList().getPlayers()) l.add(jugador(p)); return l; }
    public static Player getPlayer(UUID u) { ServerPlayer p = S.getPlayerList().getPlayer(u); return p == null ? null : jugador(p); }
    public static Player getPlayerExact(String n) { ServerPlayer p = S.getPlayerList().getPlayerByName(n); return p == null ? null : jugador(p); }
    public static BlockData createBlockData(String s) {
        try { return BlockData.de(net.minecraft.commands.arguments.blocks.BlockStateParser.parseForBlock(BuiltInRegistries.BLOCK, s, false).blockState()); } catch (Exception e) { throw new IllegalArgumentException(e.getMessage()); }
    }
    public static void broadcastMessage(String s) { S.getPlayerList().broadcastSystemMessage(ChatColor.texto(s), false); }
    public static WorldBorder createWorldBorder() { return new WorldBorder(); }
    public static io.livetok.mc.scoreboard.ScoreboardManager getScoreboardManager() { return io.livetok.mc.scoreboard.ScoreboardManager.UNO; }
}
