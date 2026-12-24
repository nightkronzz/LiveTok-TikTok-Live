package io.livetok.mod;
import java.nio.charset.StandardCharsets;
import java.util.*;
import com.google.gson.JsonObject;
import io.livetok.mc.*;
import io.livetok.mc.entity.Player;
import net.fabricmc.fabric.api.networking.v1.*;
import net.minecraft.network.FriendlyByteBuf;
import net.minecraft.network.codec.StreamCodec;
import net.minecraft.network.protocol.common.custom.CustomPacketPayload;
import net.minecraft.server.level.ServerPlayer;
/** Mensajes entre el servidor y los jugadores que llevan el mod. */
public final class Red {
    private Red() {}
    public static final int PROTOCOLO = 1;
    /** Del servidor al jugador: un tipo y sus datos. */
    public record Dato(String t, byte[] b) implements CustomPacketPayload {
        public static final Type<Dato> TIPO = new Type<>(Mundos.id("dato"));
        public static final StreamCodec<FriendlyByteBuf, Dato> CODEC = StreamCodec.of((b, d) -> { b.writeUtf(d.t); b.writeByteArray(d.b); }, b -> new Dato(b.readUtf(), b.readByteArray(1 << 20)));
        @Override public Type<Dato> type() { return TIPO; }
    }
    /** Del jugador al servidor: «llevo el mod», con su versión. */
    public record Hola(int p, String v) implements CustomPacketPayload {
        public static final Type<Hola> TIPO = new Type<>(Mundos.id("hola"));
        public static final StreamCodec<FriendlyByteBuf, Hola> CODEC = StreamCodec.of((b, d) -> { b.writeVarInt(d.p); b.writeUtf(d.v); }, b -> new Hola(b.readVarInt(), b.readUtf(64)));
        @Override public Type<Hola> type() { return TIPO; }
    }
    /** Del jugador al servidor: una orden que le manda LiveTok a través de su Minecraft. */
    public record Orden(int id, String txt) implements CustomPacketPayload {
        public static final Type<Orden> TIPO = new Type<>(Mundos.id("orden"));
        public static final StreamCodec<FriendlyByteBuf, Orden> CODEC = StreamCodec.of((b, d) -> { b.writeVarInt(d.id); b.writeUtf(d.txt, 2000); }, b -> new Orden(b.readVarInt(), b.readUtf(2000)));
        @Override public Type<Orden> type() { return TIPO; }
    }
    private static final Map<UUID, String> CON = new HashMap<>(); private static final Map<UUID, Boolean> PUEDE = new HashMap<>();
    static void registra() {
        PayloadTypeRegistry.clientboundPlay().register(Dato.TIPO, Dato.CODEC); PayloadTypeRegistry.serverboundPlay().register(Hola.TIPO, Hola.CODEC); PayloadTypeRegistry.serverboundPlay().register(Orden.TIPO, Orden.CODEC);
        ServerPlayNetworking.registerGlobalReceiver(Orden.TIPO, (o, c) -> { String r = Comandos.enviada(c.player(), o.txt); if (o.id > 0) manda(Bukkit.jugador(c.player()), "resp", r == null ? j("id", o.id, "e", "permiso") : j("id", o.id, "r", r)); });
        ServerPlayNetworking.registerGlobalReceiver(Hola.TIPO, (h, c) -> { ServerPlayer p = c.player(); boolean ok = h.p == PROTOCOLO; if (ok) { CON.put(p.getUUID(), h.v); PUEDE.remove(p.getUUID()); } LiveTok.LOG.info("[LiveTok] {} lleva el mod {}{}", p.getGameProfile().name(), h.v, ok ? "" : " (versión distinta: actualiza los dos lados)"); if (!ok) p.sendSystemMessage(ChatColor.texto("§d[LiveTok] §fTu mod es de otra versión que el del servidor: actualízalo para ver los modelos y la pantalla de LiveTok.")); else { if (!h.v.equals(LiveTok.version())) p.sendSystemMessage(ChatColor.texto("§d[LiveTok] §fTu Minecraft lleva el mod " + h.v + " y el servidor el " + LiveTok.version() + ". Pon la misma versión en los dos para ver los ataques nuevos.")); if (LiveTok.motor != null) LiveTok.motor.modListo(Bukkit.jugador(p)); } });
    }
    static void olvida(UUID u) { CON.remove(u); PUEDE.remove(u); }
    /** Avisa a cada jugador con el mod de si puede mandar órdenes (y de cuándo cambia). */
    static void permisos() { for (Player p : Bukkit.getOnlinePlayers()) { if (!tiene(p)) continue; boolean si = Mundos.manda(p); if (!Boolean.valueOf(si).equals(PUEDE.put(p.getUniqueId(), si))) manda(p, "puede", j("op", si ? 1 : 0, "v", LiveTok.version())); } }
    /** Acabó una ronda: lo sabe el LiveTok de quien maneja el servidor. */
    public static void ronda(boolean gana) { for (Player p : Bukkit.getOnlinePlayers()) if (tiene(p) && Mundos.manda(p)) manda(p, "ronda", j("g", gana ? 1 : 0)); }
    static String version(Player p) { return CON.get(p.getUniqueId()); }
    /** Lleva la misma versión que el servidor: sabe dibujar todo lo de esta. */
    public static boolean alDia(Player p) { return LiveTok.version().equals(version(p)); }
    public static boolean tiene(ServerPlayer p) { return CON.containsKey(p.getUUID()); }
    public static boolean tiene(Player p) { return CON.containsKey(p.getUniqueId()); }
    public static void manda(Player p, String t, byte[] b) { if (tiene(p) && !p.jug().hasDisconnected()) ServerPlayNetworking.send(p.jug(), new Dato(t, b)); }
    public static void manda(Player p, String t, JsonObject o) { if (tiene(p)) manda(p, t, o.toString().getBytes(StandardCharsets.UTF_8)); }
    /** A todos los que están en ese mundo y llevan el mod. */
    public static void todos(World w, String t, byte[] b) { for (Player p : w.getPlayers()) manda(p, t, b); }
    public static void todos(World w, String t, JsonObject o) { byte[] b = null; for (Player p : w.getPlayers()) if (tiene(p)) { if (b == null) b = o.toString().getBytes(StandardCharsets.UTF_8); manda(p, t, b); } }
    private static JsonObject j(Object... kv) { JsonObject o = new JsonObject(); for (int i = 0; i < kv.length; i += 2) if (kv[i + 1] instanceof Number n) o.addProperty((String) kv[i], n); else o.addProperty((String) kv[i], String.valueOf(kv[i + 1])); return o; }
    public static JsonObject json(Object... kv) { return j(kv); }
    public static void titulo(Player p, String t, String s, int in, int stay, int out) { manda(p, "titulo", j("t", t, "s", s, "in", in, "q", stay, "out", out)); }
    public static void tituloVivo(Player p, String t, String s, String c1, String c2, String fu, int ticks) { manda(p, "vivo", j("t", t, "s", s, "c1", c1, "c2", c2, "fu", fu, "q", ticks)); }
    public static void aviso(Player p, String by, String que, String c1, String c2) { manda(p, "aviso", j("by", by, "q", que, "c1", c1, "c2", c2)); }
    private static double r(double v) { return Math.round(v * 100) / 100.0; }
    /** Círculo rojo en el suelo que avisa de dónde va a caer algo. */
    public static void marca(Location l, double r, int ticks, String color) { todos(l.getWorld(), "marca", j("x", r(l.getX()), "y", r(l.getY()), "z", r(l.getZ()), "r", r(r), "t", ticks, "c", color)); }
    /** Onda que se abre desde un punto. */
    public static void onda(Location l, double r, int ticks, String color) { todos(l.getWorld(), "onda", j("x", r(l.getX()), "y", r(l.getY()), "z", r(l.getZ()), "r", r(r), "t", ticks, "c", color)); }
    /** Bola de fuego que crece y se deshace. */
    public static void bola(Location l, double r, int ticks, String color) { todos(l.getWorld(), "bola", j("x", r(l.getX()), "y", r(l.getY()), "z", r(l.getZ()), "r", r(r), "t", ticks, "c", color)); }
    /** Haz de luz entre dos puntos. */
    public static void haz(Location a, Location b, double r, int ticks, String color) { todos(a.getWorld(), "haz", j("x", r(a.getX()), "y", r(a.getY()), "z", r(a.getZ()), "x2", r(b.getX()), "y2", r(b.getY()), "z2", r(b.getZ()), "r", r(r), "t", ticks, "c", color)); }
    /** Haz cuyos dos extremos se mueven mientras dura: de «a» y «b» a «a2» y «b2». */
    public static void haz(Location a, Location b, Location a2, Location b2, double r, int ticks, String color) { JsonObject o = j("x", r(a.getX()), "y", r(a.getY()), "z", r(a.getZ()), "x2", r(b.getX()), "y2", r(b.getY()), "z2", r(b.getZ()), "r", r(r), "t", ticks, "c", color, "fijo", 1); o.add("mv", lista(a2.getX() - a.getX(), a2.getY() - a.getY(), a2.getZ() - a.getZ(), b2.getX() - b.getX(), b2.getY() - b.getY(), b2.getZ() - b.getZ())); todos(a.getWorld(), "haz", o); }
    private static com.google.gson.JsonArray lista(double... v) { var a = new com.google.gson.JsonArray(); for (double q : v) a.add(r(q)); return a; }
    private static void punto(String t, Location l, double r, int ticks, String color, boolean fijo) { JsonObject o = j("x", r(l.getX()), "y", r(l.getY()), "z", r(l.getZ()), "r", r(r), "t", ticks, "c", color); if (fijo) o.addProperty("fijo", 1); todos(l.getWorld(), t, o); }
    /** Cúpula de energía que se abre desde un punto. */
    public static void esfera(Location l, double r, int ticks, String color) { punto("esfera", l, r, ticks, color, false); }
    /** Luz en el aire: un destello o, si es fija, una carga que crece y aguanta. */
    public static void brillo(Location l, double r, int ticks, String color, boolean fijo) { punto("brillo", l, r, ticks, color, fijo); }
    /** Hilos de luz que caen hacia un punto. */
    public static void aspira(Location l, double r, int ticks, String color) { punto("aspira", l, r, ticks, color, false); }
    /** Nube de gas y estrellas. */
    public static void nebula(Location l, double r, int ticks, String color) { punto("nebula", l, r, ticks, color, false); }
    /** Constelación: puntos (x, y) y las parejas que se unen; «lado» es la derecha del dibujo. */
    public static void trazos(Location l, double esc, int ticks, String color, io.livetok.mc.util.Vector lado, double[] puntos, int[] lineas) { JsonObject o = j("x", r(l.getX()), "y", r(l.getY()), "z", r(l.getZ()), "r", r(esc), "t", ticks, "c", color); o.add("mv", lista(lado.getX(), 0, lado.getZ())); o.add("p", lista(puntos)); var a = new com.google.gson.JsonArray(); for (int q : lineas) a.add(q); o.add("l", a); todos(l.getWorld(), "trazos", o); }
    public static void sacude(Player p, double f, int ticks) { manda(p, "sacude", j("f", r(f), "t", ticks)); }
    public static void destello(Player p, String color, double f, int ticks) { manda(p, "destello", j("c", color, "f", r(f), "t", ticks)); }
}
