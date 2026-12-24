package io.livetok.mod.client;
import java.net.URI;
import java.net.http.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.time.Duration;
import java.util.concurrent.*;
import com.google.gson.*;
import com.mojang.brigadier.arguments.StringArgumentType;
import io.livetok.mc.ChatColor;
import io.livetok.mod.*;
import net.fabricmc.fabric.api.client.command.v2.*;
import net.fabricmc.fabric.api.client.networking.v1.ClientPlayNetworking;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.SharedConstants;
import net.minecraft.client.Minecraft;
/**
 * Une este Minecraft con LiveTok. LiveTok manda cada regalo a tu Minecraft y tu Minecraft lo pasa al servidor en el que estás,
 * con tus permisos: vale cualquier servidor con el mod (alquilado, de un amigo) y también tu propio mundo, sin abrir puertos.
 */
final class Enlace implements WebSocket.Listener {
    private static final String P = "§d[LiveTok]§r ";
    private record Destino(String host, int puerto, String clave) {}
    private static final ScheduledExecutorService HILO = Executors.newSingleThreadScheduledExecutor(r -> { Thread t = new Thread(r, "LiveTok"); t.setDaemon(true); return t; });
    private static HttpClient red; private static volatile WebSocket ws; private static volatile Destino actual; private static volatile boolean conectando;
    private static volatile long oido; private static volatile String dice = ""; private static CompletableFuture<?> cola = CompletableFuture.completedFuture(null); private static int turno;
    /** Lo que se sabe del servidor en el que estás. */
    private static volatile boolean puede, uso; private static volatile String sv = ""; private static int t; private static boolean avisado;
    private final Destino d; private final StringBuilder b = new StringBuilder(); private Enlace(Destino d) { this.d = d; }

    static void registra() {
        HILO.scheduleWithFixedDelay(Enlace::late, 2, 5, TimeUnit.SECONDS);
        ClientCommandRegistrationCallback.EVENT.register((k, a) -> k.register(ClientCommands.literal("livetok").executes(c -> { c.getSource().sendFeedback(ChatColor.texto(P + cuenta())); return 1; })
            .then(ClientCommands.argument("orden", StringArgumentType.greedyString()).executes(c -> { c.getSource().sendFeedback(ChatColor.texto(P + orden(StringArgumentType.getString(c, "orden").trim()))); return 1; }))));
    }
    private static String cuenta() { Destino q = actual; return ws == null ? "Sin conexión con LiveTok. Ábrelo en este PC o, si está en otro, escribe la orden que sale en LiveTok → Minecraft." : "Conectado con LiveTok" + (q == null || local(q) ? "" : " en " + q.host) + (listo() ? "" : ". " + falta()); }
    private static boolean local(Destino q) { return q.host.equals("127.0.0.1"); }
    private static String orden(String s) {
        if (s.equals("olvida")) { try { Files.deleteIfExists(guardado()); } catch (java.io.IOException e) { return "§cNo se pudo borrar: " + e.getMessage(); } WebSocket w = ws; if (w != null && actual != null && !local(actual)) suelta(w); return "Olvidado: este Minecraft ya no se une a LiveTok de otro PC."; }
        String[] v = s.split("\\s+"); String[] h = v[0].split(":", 2); int p = 8787; try { if (h.length > 1) p = Integer.parseInt(h[1]); } catch (NumberFormatException e) { p = 0; }
        if (v.length != 2 || !v[1].matches("\\d{6}") || !h[0].matches("[\\w.-]{1,80}") || p < 1 || p > 65535) return "§cEscribe la orden tal como sale en LiveTok → Minecraft. Ejemplo: /livetok 192.168.1.20 123456";
        Destino q = new Destino(h[0], p, ""); String c = v[1]; HILO.execute(() -> { WebSocket w = ws; if (w != null) suelta(w); conecta(q, c); }); return "Buscando LiveTok en " + h[0] + "…";
    }

    // ---------- a qué LiveTok se une ----------
    private static Path guardado() { return FabricLoader.getInstance().getConfigDir().resolve("livetok/enlace.json"); }
    private static Destino lee(Path p, String host) { try { if (p == null || !Files.isRegularFile(p)) return null; JsonObject o = JsonParser.parseString(Files.readString(p)).getAsJsonObject(); return new Destino(host == null ? o.get("host").getAsString() : host, o.get("puerto").getAsInt(), o.get("clave").getAsString()); } catch (Exception e) { return null; } }
    /** Si LiveTok está en este PC, deja aquí su puerto y su clave. */
    private static Path delPc() { String p = System.getProperty("livetok.enlace"), a = System.getenv("APPDATA"); return p != null ? Path.of(p) : a == null ? null : Path.of(a, "LiveTok", "data", "enlace.json"); }
    private static Destino siguiente() { Destino otro = lee(guardado(), null), aqui = lee(delPc(), "127.0.0.1"); return otro == null ? aqui : aqui == null || turno++ % 2 == 0 ? otro : aqui; }
    private static void late() {
        try {
            WebSocket w = ws; if (w != null) { if (System.nanoTime() - oido > 30_000_000_000L || w.isInputClosed() || w.isOutputClosed()) suelta(w); else if (!dice.isEmpty()) manda(dice); return; }
            if (conectando) return; Destino q = siguiente(); if (q != null) conecta(q, null);
        } catch (Throwable e) { LiveTok.LOG.warn("[LiveTok] Enlace: {}", e.toString()); }
    }
    private static void conecta(Destino q, String codigo) {
        if (red == null) red = HttpClient.newBuilder().version(HttpClient.Version.HTTP_1_1).connectTimeout(Duration.ofSeconds(3)).executor(HILO).build();
        conectando = true; WebSocket.Builder k = red.newWebSocketBuilder().connectTimeout(Duration.ofSeconds(4)); if (codigo == null) k.header("X-LiveTok", q.clave); else k.header("X-LiveTok-Codigo", codigo);
        k.buildAsync(URI.create("ws://" + q.host + ":" + q.puerto + "/ws?role=minecraft"), new Enlace(q)).whenComplete((w, e) -> {
            conectando = false; if (e == null) return; Throwable c = e instanceof CompletionException && e.getCause() != null ? e.getCause() : e;
            if (codigo != null) dilo(c instanceof WebSocketHandshakeException ? "§cLiveTok no aceptó el código. Pide otro en LiveTok → Minecraft: cada uno vale una sola vez." : "§cNo encuentro LiveTok en " + q.host + ". Comprueba que está abierto y con la red local activada.");
        });
    }
    private static void suelta(WebSocket w) { if (ws == w) { ws = null; actual = null; uso = false; } w.abort(); }
    private static synchronized void manda(String s) { WebSocket w = ws; if (w == null) return; cola = cola.handle((x, e) -> null).thenCompose(x -> w.sendText(s, true)); }
    private static void dilo(String s) { Minecraft mc = Minecraft.getInstance(); mc.execute(() -> { if (mc.player != null) mc.player.sendSystemMessage(ChatColor.texto(P + s)); }); }

    // ---------- lo que llega de LiveTok ----------
    @Override public void onOpen(WebSocket w) { oido = System.nanoTime(); ws = w; actual = d; synchronized (Enlace.class) { cola = CompletableFuture.completedFuture(null); } if (!dice.isEmpty()) manda(dice); w.request(1); }
    @Override public CompletionStage<?> onText(WebSocket w, CharSequence s, boolean fin) {
        oido = System.nanoTime(); if (b.length() + s.length() > 65536) { suelta(w); return null; } b.append(s);
        if (fin) { String x = b.toString(); b.setLength(0); try { recibe(JsonParser.parseString(x).getAsJsonObject()); } catch (Exception e) { LiveTok.LOG.warn("[LiveTok] Enlace: {}", e.toString()); } } w.request(1); return null;
    }
    @Override public CompletionStage<?> onClose(WebSocket w, int c, String r) { suelta(w); return null; }
    @Override public void onError(WebSocket w, Throwable e) { suelta(w); }
    private void recibe(JsonObject o) throws java.io.IOException {
        switch (Cliente.s(o, "k")) {
            case "latido" -> uso = Cliente.n(o, "uso", 0) > 0;
            case "clave" -> { JsonObject q = new JsonObject(); q.addProperty("host", d.host); q.addProperty("puerto", d.puerto); q.addProperty("clave", Cliente.s(o, "t")); Files.createDirectories(guardado().getParent()); Files.writeString(guardado(), q.toString(), StandardCharsets.UTF_8); dilo("§aUnido a LiveTok en " + d.host + ". La próxima vez se conecta solo."); }
            case "orden" -> { int id = (int) Cliente.n(o, "id", 0); String s = Cliente.s(o, "o"); Minecraft mc = Minecraft.getInstance(); mc.execute(() -> pasa(mc, id, s)); }
            default -> { }
        }
    }
    private static void responde(int id, String que, String v) { JsonObject o = new JsonObject(); o.addProperty("k", "resp"); o.addProperty("id", id); o.addProperty(que, v); manda(o.toString()); }
    /** Una orden de LiveTok: se la pasa al servidor en el que estás, si puede cumplirla. */
    private static void pasa(Minecraft mc, int id, String s) {
        String f = estorba(mc); if (!f.isEmpty()) { responde(id, "e", f); return; } if (s.isEmpty() || s.length() > 2000) { responde(id, "e", "larga"); return; }
        // En pausa el mundo no avanza: el regalo espera y sale al volver, pero nadie se queda esperando la respuesta.
        if (mc.isPaused()) { boolean mira = s.matches("lt (modo estado|info|score)"); responde(id, mira ? "e" : "r", mira ? "pausa" : ""); if (mira) return; id = 0; }
        ClientPlayNetworking.send(new Red.Orden(id, s));
    }

    // ---------- lo que se sabe del servidor ----------
    private static String estorba(Minecraft mc) { return mc.getConnection() == null || mc.player == null ? "fuera" : !ClientPlayNetworking.canSend(Red.Hola.TIPO) ? "sinmod" : !ClientPlayNetworking.canSend(Red.Orden.TIPO) ? "viejo" : !puede ? "permiso" : ""; }
    private static boolean listo() { return estorba(Minecraft.getInstance()).isEmpty(); }
    private static String falta() { return switch (estorba(Minecraft.getInstance())) { case "fuera" -> "Entra en tu servidor o en tu mundo"; case "sinmod" -> "Este servidor no lleva el mod de LiveTok"; case "viejo" -> "Este servidor lleva un mod de LiveTok antiguo: actualízalo"; case "permiso" -> "Te falta ser operador: escribe «op " + Minecraft.getInstance().getUser().getName() + "» en la consola del servidor"; default -> ""; }; }
    static void sale() { puede = false; sv = ""; avisado = false; }
    static void recibe(String t, JsonObject o) {
        switch (t) {
            case "puede" -> { puede = Cliente.n(o, "op", 0) > 0; sv = Cliente.s(o, "v"); }
            case "resp" -> { int id = (int) Cliente.n(o, "id", 0); if (id > 0) responde(id, o.has("e") ? "e" : "r", Cliente.s(o, o.has("e") ? "e" : "r")); }
            case "ronda" -> { JsonObject q = new JsonObject(); q.addProperty("k", "ronda"); q.addProperty("gana", Cliente.n(o, "g", 0) > 0); manda(q.toString()); }
            default -> { }
        }
    }
    static void tick(Minecraft mc) {
        if (++t % 10 != 0) return; String f = estorba(mc); JsonObject o = new JsonObject(); o.addProperty("k", "estado"); o.addProperty("v", LiveTok.version()); o.addProperty("mc", SharedConstants.getCurrentVersion().name()); o.addProperty("j", mc.getUser().getName()); o.addProperty("falta", f); o.addProperty("pausa", mc.isPaused());
        boolean solo = mc.hasSingleplayerServer(); o.addProperty("solo", solo); o.addProperty("sitio", f.equals("fuera") ? "" : solo ? mc.getSingleplayerServer().getWorldData().getLevelName() : mc.getCurrentServer() == null ? "" : mc.getCurrentServer().name); o.addProperty("sv", f.equals("fuera") ? "" : sv);
        String s = o.toString(); if (!s.equals(dice)) { dice = s; manda(s); }
        if (ws != null && uso && !avisado && f.isEmpty() && mc.player != null) { avisado = true; mc.player.sendOverlayMessage(ChatColor.texto("§dLiveTok §fconectado")); }
    }
}
