package io.livetok.modos;

import io.livetok.mod.*;
import java.io.File;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.UUID;
import java.util.function.IntPredicate;

import io.livetok.mc.Bukkit;
import io.livetok.mc.Color;
import io.livetok.mc.GameMode;
import io.livetok.mc.Location;
import io.livetok.mc.Material;
import io.livetok.mc.World;
import io.livetok.mc.block.Block;
import io.livetok.mc.block.data.BlockData;
import io.livetok.mc.entity.BlockDisplay;
import io.livetok.mc.entity.Display;
import io.livetok.mc.entity.Entity;
import io.livetok.mc.entity.FallingBlock;
import io.livetok.mc.entity.LivingEntity;
import io.livetok.mc.entity.Player;
import io.livetok.mc.entity.TNTPrimed;
import io.livetok.mc.entity.TextDisplay;
import io.livetok.mc.event.EventHandler;
import io.livetok.mc.event.EventPriority;
import io.livetok.mc.event.Listener;
import io.livetok.mc.inventory.ItemStack;
import io.livetok.mc.scheduler.BukkitTask;
import io.livetok.mc.scoreboard.DisplaySlot;
import io.livetok.mc.scoreboard.Objective;
import io.livetok.mc.scoreboard.Scoreboard;
import io.livetok.mc.util.Transformation;
import io.livetok.mc.util.Vector;
import org.joml.AxisAngle4f;
import org.joml.Vector3f;

import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;

import io.livetok.mc.text.BossBar;
import io.livetok.mc.text.Component;
import io.livetok.mc.text.Title;

/** Motor de los modos: mundo propio, cuenta atrás, victorias, textos, marcadores, cola de regalos y protección. */
public final class Motor implements Listener {
    static final class Def {
        String id, n, amb, bioma, ic, fu; String[] c; int hora, i; final Map<String, int[]> op = new LinkedHashMap<>(); final Map<String, String> t = new HashMap<>(); final Set<String> ef = new HashSet<>(); final Map<String, String> nom = new HashMap<>();
    }
    enum E { NADA, OBRA, JUGANDO, GANADO, PERDIDO }

    final LiveTok pl; final Map<String, Def> defs = new LinkedHashMap<>(); final Map<String, String[]> comunes = new HashMap<>(); final Map<String, String> mobs = new HashMap<>();
    JsonObject cfg = new JsonObject(); World arena; Modo modo; E estado = E.NADA; Fx fx;
    final List<UUID> dentro = new ArrayList<>(); final Set<Entity> ents = Collections.newSetFromMap(new LinkedHashMap<>()); final List<Modelo> modelos = new ArrayList<>();
    final Map<UUID, Object[]> tnts = new HashMap<>(); final Map<UUID, Integer> burbuja = new HashMap<>();
    int victorias, derrotas, vidas, cuenta = -1, cuentaTotal, num, tick, extra; final ArrayDeque<String[]> cola = new ArrayDeque<>(); final ArrayDeque<String> ultimos = new ArrayDeque<>();
    BossBar barra; Scoreboard tabla; Objective obj; final Set<BukkitTask> tareas = Collections.newSetFromMap(new java.util.concurrent.ConcurrentHashMap<>());

    public Motor(LiveTok pl) {
        this.pl = pl; arena = Bukkit.getWorld("livetok:arena"); if (arena == null) pl.getLogger().warning("Falta el mundo de las arenas"); fx = new Fx(this);
        try (var r = new InputStreamReader(pl.getResource("modos.json"), StandardCharsets.UTF_8)) {
            JsonObject j = JsonParser.parseReader(r).getAsJsonObject();
            for (var e : j.getAsJsonObject("comunes").entrySet()) { JsonArray a = e.getValue().getAsJsonArray(); comunes.put(e.getKey(), new String[] { a.get(0).getAsString(), a.get(1).getAsString(), a.get(2).getAsString() }); }
            for (var e : j.getAsJsonObject("mobs").entrySet()) mobs.put(e.getKey(), e.getValue().getAsString());
            for (var e : j.getAsJsonArray("modos")) {
                JsonObject o = e.getAsJsonObject(); Def d = new Def(); d.id = o.get("id").getAsString(); d.n = o.get("n").getAsString(); d.amb = o.get("amb").getAsString(); d.bioma = o.get("bioma").getAsString(); d.fu = o.get("fu").getAsString(); d.hora = o.get("hora").getAsInt(); d.i = defs.size();
                d.c = new String[] { o.getAsJsonArray("c").get(0).getAsString(), o.getAsJsonArray("c").get(1).getAsString() };
                for (var x : o.getAsJsonObject("op").entrySet()) { JsonArray a = x.getValue().getAsJsonArray(); d.op.put(x.getKey(), new int[] { a.get(0).getAsInt(), a.get(1).getAsInt(), a.get(2).getAsInt() }); }
                for (var x : o.getAsJsonObject("t").entrySet()) d.t.put(x.getKey(), x.getValue().getAsString());
                for (var x : o.getAsJsonArray("ef")) { JsonArray a = x.getAsJsonArray(); d.ef.add(a.get(0).getAsString()); d.nom.put(a.get(0).getAsString(), a.get(1).getAsString()); }
                defs.put(d.id, d);
            }
        } catch (Exception e) { pl.getLogger().warning("Modos: " + e); }
        try { File f = fcfg(); if (f.exists()) cfg = JsonParser.parseString(Files.readString(f.toPath())).getAsJsonObject(); } catch (Exception e) { /* vacío */ }
        io.livetok.mc.event.Event.registra(this);
        Bukkit.getScheduler().runTaskTimer(pl, this::latido, 20L, 1L);
    }
    File fcfg() { return new File(pl.getDataFolder(), "modos-ajustes.json"); }

    // ------------------------------------------------------------------ ajustes y textos
    JsonObject mi(String id, String que) { try { return cfg.getAsJsonObject(id).getAsJsonObject(que); } catch (Throwable e) { return null; } }
    final Map<String, Integer> forzados = new HashMap<>();
    int op(String k) {
        if (forzados.containsKey(k)) return forzados.get(k);
        int[] q = modo == null || modo.d == null ? null : modo.d.op.get(k); if (q == null) return 0;
        JsonObject o = mi(modo.d.id, "op"); try { if (o != null && o.has(k)) return U.lim((int) o.get(k).getAsDouble(), q[1], q[2]); } catch (Throwable e) { /* valor raro */ }
        return q[0];
    }
    String txt(String k) {
        if (modo == null || modo.d == null) return "";
        JsonObject o = mi(modo.d.id, "t"); String s = o != null && o.has(k) ? o.get(k).getAsString() : modo.d.t.getOrDefault(k, "");
        Player p = jug();
        return U.limpia(s).replace("{jugador}", p == null ? "" : p.getName()).replace("{victorias}", "" + victorias).replace("{derrotas}", "" + derrotas).replace("{meta}", "" + op("meta"));
    }
    String ajuste(String k, String def) { try { JsonObject o = mi(modo.d.id, "x"); if (o != null && o.has(k)) return o.get(k).getAsString(); } catch (Throwable e) { /* sin ajuste */ } return def; }
    String c1() { return modo == null || modo.d == null ? "#ff5edb" : ajuste("c1", modo.d.c[0]).matches("#[0-9a-fA-F]{6}") ? ajuste("c1", modo.d.c[0]) : modo.d.c[0]; }
    String c2() { return modo == null || modo.d == null ? "#5ef2ff" : ajuste("c2", modo.d.c[1]).matches("#[0-9a-fA-F]{6}") ? ajuste("c2", modo.d.c[1]) : modo.d.c[1]; }
    String grad(String s) { return "<gradient:" + c1() + ":" + c2() + ">" + s + "</gradient>"; }
    /** Familia de letras 3D de los títulos: la del modo, otra elegida o ninguna. */
    String fuente() { if (modo == null || modo.d == null) return "no"; String f = ajuste("fuente", "auto"); return f.equals("no") || Letras.FA.contains(f) ? f : modo.d.fu; }
    String tema(String s, boolean grande) { String f = fuente(); if (f.equals("no") || s.isEmpty()) return s; List<Player> l = jugs(); if (l.isEmpty()) return s; for (Player p : l) if (!Red.tiene(p)) return s; return Letras.viste(s, f, grande); }
    /** El jugador acaba de cargar las letras: se repite la presentación. */
    public void modListo(Player p) { if (modo == null || modo.d == null || !esta(p)) return; if (barra != null) p.hideBossBar(barra); if (tabla != null) p.setScoreboard(Bukkit.getScoreboardManager().getMainScoreboard()); hud = ""; for (Modelo x : modelos) x.nace(p); letrasListas(p); }
    void letrasListas(Player p) { if (modo != null && modo.d != null && esta(p) && estado != E.NADA) tituloVivo(p, txt("titulo").toUpperCase(), "<white>" + est(txt("objetivo")) + "</white>", 60); }
    String est(String s) { return ajuste("letra", "mini").equals("mini") ? U.mini(s) : s; }

    // ------------------------------------------------------------------ comandos
    public String comando(Args a, List<Player> ps) {
        String id = a.s(0, "estado"), acc = verbo(a.s(1, "start"));
        switch (id) {
            case "lista": return String.join(" ", defs.keySet());
            case "estado": return estadoJson();
            case "stop": case "parar": parar(true); return "Modo terminado";
            case "reset": case "reiniciar": case "win": case "ganar": case "lose": case "perder": case "tp": case "ir": acc = verbo(id); id = ""; break;
            case "cfg": {
                // Los ajustes llegan en trozos porque un comando de RCON tiene un tamaño máximo: cfg <modo> <i> <n> <base64url>
                int ci = a.n(2, 0), cn = a.n(3, 1); if (ci == 0) trozos.setLength(0); trozos.append(a.s(4, "")); if (ci < cn - 1) return "Parte " + (ci + 1) + "/" + cn;
                try { String j = new String(java.util.Base64.getUrlDecoder().decode(trozos.toString()), StandardCharsets.UTF_8); cfg.add(a.s(1, "x"), JsonParser.parseString(j).getAsJsonObject()); pl.getDataFolder().mkdirs(); Files.writeString(fcfg().toPath(), cfg.toString()); } catch (Exception e) { throw new IllegalArgumentException("Ajustes no válidos"); }
                if (modo != null && modo.d != null && modo.d.id.equals(a.s(1, "x"))) { pintaBarra(); pintaTabla(); }
                return "Ajustes guardados";
            }
            default: break;
        }
        if (id.isEmpty() || !acc.equals("start") && defs.containsKey(id)) {
            if (acc.equals("stop")) { parar(true); return "Modo terminado"; }
            if (modo == null || modo.d == null) return "No hay ningún modo en marcha";
            switch (acc) { case "reset": reinicia(); return "Otra ronda"; case "win": ganar(); return "Victoria"; case "lose": perder(); return "Derrota"; case "tp": for (Player p : ps) entra(p); return "Dentro"; default: throw new IllegalArgumentException("Acción: start, stop, reset, win, lose o tp"); }
        }
        if (!defs.containsKey(id)) throw new IllegalArgumentException("Modo desconocido: " + id + " (" + String.join(", ", defs.keySet()) + ")");
        if (ps.isEmpty()) throw new IllegalArgumentException("Entra primero en el servidor con tu personaje");
        iniciar(id, ps, a.opt); return "Modo " + defs.get(id).n + " en marcha";
    }
    static String verbo(String s) { return switch (s.toLowerCase()) { case "iniciar", "empezar", "inicio", "start" -> "start"; case "parar", "terminar", "quitar", "salir", "stop" -> "stop"; case "reiniciar", "otra", "reset" -> "reset"; case "ganar", "win" -> "win"; case "perder", "lose" -> "lose"; case "ir", "entrar", "tp" -> "tp"; default -> s; }; }
    private final StringBuilder trozos = new StringBuilder();
    String estadoJson() {
        JsonObject o = new JsonObject(); o.addProperty("modo", modo == null || modo.d == null ? "" : modo.d.id); o.addProperty("estado", estado.name()); o.addProperty("victorias", victorias); o.addProperty("derrotas", derrotas);
        o.addProperty("vidas", vidas); o.addProperty("cuenta", cuenta); o.addProperty("info", modo == null ? "" : quitaTags(modo.estado())); o.addProperty("entidades", ents.size()); o.addProperty("modelos", modelos.size()); o.addProperty("cola", cola.size()); return o.toString();
    }
    public static String quitaTags(String s) { return s.replaceAll("<[^>]*>", ""); }

    /** lt e <efecto> [cantidad] by=usuario: el efecto del modo o, si no lo tiene, el común. */
    public String efecto(Args a, String by, List<Player> ps) {
        String e = a.s(0, "").toLowerCase(); by = U.limpia(by);
        if (modo == null) { if (ps.isEmpty()) throw new IllegalArgumentException("No hay jugadores conectados"); libre(ps); }
        String nom = nombre(e); if (nom == null) throw new IllegalArgumentException("Efecto desconocido: " + e);
        int n = a.n(1, defecto(e));
        if (modo.d != null) { if (cola.size() < 400) cola.add(new String[] { e, "" + n, by, "" }); } else for (Player p : ps) if (cola.size() < 400) cola.add(new String[] { e, "" + n, by, p.getUniqueId().toString() });
        return nom + (n > 1 ? " ×" + n : "");
    }
    int defecto(String e) { try { return Integer.parseInt(comunes.get(e)[1]); } catch (Throwable x) { return 1; } }
    String nombre(String e) { if (modo != null && modo.d != null && modo.d.ef.contains(e)) return modo.d.nom.get(e); if (comunes.containsKey(e)) return comunes.get(e)[0]; if (mobs.containsKey(e)) return mobs.get(e); return LiveTok.mobType(e) != null ? e.replace('_', ' ') : null; }

    void lanza(String e, int n, String by) {
        String nom = nombre(e); if (nom == null) return;
        boolean seg = comunes.containsKey(e) && !(modo.d != null && modo.d.ef.contains(e)) && comunes.get(e)[2].equals("s");
        aviso(by, seg ? nom + " (" + n + " s)" : n > 1 ? nom + " ×" + n : nom);
        try {
            if (modo.d != null && modo.d.ef.contains(e) && modo.efecto(e, n, by)) return;
            if (comunes.containsKey(e)) { fx.lanza(e, n, by); return; }
            for (int i = 0; i < U.lim(n, 1, 40); i++) { Location l = modo.blanco().add(0, .2, 0); LivingEntity x = modo.mob(e, fx.suelo(l), by); if (x != null) modo.objetivo(x, jug()); }
        } catch (Throwable x) { pl.getLogger().aviso("Efecto " + e, x); }
    }

    // ------------------------------------------------------------------ jugadores
    Player jug() { for (UUID u : dentro) { Player p = Bukkit.getPlayer(u); if (p != null && p.isOnline()) return p; } return null; }
    List<Player> jugs() { List<Player> l = new ArrayList<>(); for (UUID u : dentro) { Player p = Bukkit.getPlayer(u); if (p != null && p.isOnline() && !p.isDead()) l.add(p); } return l; }
    /** En nuestros mundos no saltan logros ni recetas: lo que se lleva allí es prestado. */
    public boolean prestado(java.util.UUID u) { return modo != null && modo.d != null && !modo.mundoReal() && dentro.contains(u); }
    boolean esta(Player p) { return dentro.contains(p.getUniqueId()); }
    boolean protegido(Player p) { return burbuja.getOrDefault(p.getUniqueId(), 0) > tick; }
    /** Con la burbuja puesta, las explosiones ni dañan ni empujan. */
    public boolean aSalvo(UUID u) { return modo != null && burbuja.getOrDefault(u, 0) > tick; }
    void lleva(Player p, Location l) { if (p.getVehicle() != null) p.leaveVehicle(); p.setFallDistance(0); p.setVelocity(new Vector()); p.teleport(l); p.setFallDistance(0); }

    java.nio.file.Path ficha(UUID u) { return pl.getDataFolder().toPath().resolve("jugadores/" + u + ".nbt"); }
    boolean hayFicha(Player p) { return Files.exists(ficha(p.getUniqueId())); }
    void guarda(Player p) { if (!hayFicha(p)) try { Location l = p.getLocation(); Ficha.guarda(p, mio(l.getWorld()) ? Bukkit.getWorlds().get(0).getSpawnLocation() : l, ficha(p.getUniqueId())); } catch (Exception e) { pl.getLogger().aviso("No se pudo guardar el inventario", e); throw new IllegalStateException("No se pudo guardar tu inventario; el modo no empieza para no perderlo"); } }
    final Map<UUID, Location> vuelta = new HashMap<>();
    /** Si se paró el modo mientras el jugador aún viajaba a la arena, vuelve a su sitio en cuanto llega. */
    void deVuelta(Player p) { if (!p.isOnline() || esta(p) || !mio(p.getWorld()) || hayFicha(p)) return; Location l = vuelta.get(p.getUniqueId()); lleva(p, l == null || l.getWorld() == null ? Bukkit.getWorlds().get(0).getSpawnLocation() : l); }
    void devuelve(Player p) {
        java.nio.file.Path f = ficha(p.getUniqueId()); limpiaJugador(p); if (!Files.exists(f)) return;
        try { Location l = Ficha.lugar(f); vuelta.put(p.getUniqueId(), l); lleva(p, l); Bukkit.getScheduler().runTaskLater(pl, () -> deVuelta(p), 3L); Ficha.devuelve(p, f); Files.deleteIfExists(f); } catch (Exception e) { pl.getLogger().aviso("No se pudo devolver el inventario", e); }
    }
    void limpiaJugador(Player p) {
        p.leaveVehicle(); for (var e : new ArrayList<>(p.getActivePotionEffects())) p.removePotionEffect(e.getType());
        p.setFireTicks(0); p.setFreezeTicks(0); p.setFallDistance(0); p.setGlowing(false); p.setWalkSpeed(.2f); p.setGravity(true); U.atr(p, "MAX_HEALTH", 20); U.atr(p, "STEP_HEIGHT", .6); p.setHealth(20); p.setFoodLevel(20); p.setSaturation(10);
    }

    // ------------------------------------------------------------------ mundo propio
    // ------------------------------------------------------------------ inicio y final
    void libre(List<Player> ps) { modo = new Modos4.Libre(); modo.m = this; Player p = ps.get(0); modo.w = p.getWorld(); modo.X = p.getLocation().getBlockX(); modo.Y = p.getLocation().getBlockY(); modo.Z = p.getLocation().getBlockZ(); dentro.clear(); for (Player q : ps) dentro.add(q.getUniqueId()); estado = E.JUGANDO; }

    void iniciar(String id, List<Player> ps, Map<String, String> opt) {
        // Los modos que van en tu mundo no pueden empezar dentro de la arena del anterior: antes hay que devolver a los jugadores.
        boolean segunda = modo != null && modo.d != null; parar(Modos.crea(id).mundoReal()); for (Player p : ps) p.renace();
        Def d = defs.get(id); Modo x = Modos.crea(id); x.m = this; x.d = d; modo = x; forzados.clear(); hud = ""; Mundos.sueltan(x instanceof Modos3.OneBlock);
        for (var e : opt.entrySet()) if (d.op.containsKey(e.getKey())) try { int[] q = d.op.get(e.getKey()); forzados.put(e.getKey(), U.lim(Integer.parseInt(e.getValue()), q[1], q[2])); } catch (NumberFormatException q) { /* sigue */ }
        victorias = derrotas = 0; extra = 0; avance = 0; cuenta = -1; cola.clear(); ultimos.clear(); vidas = op("vidas"); estado = E.OBRA;
        dentro.clear(); for (Player p : ps) dentro.add(p.getUniqueId());
        if (x.mundoReal()) { Player p = ps.get(0); x.w = p.getWorld(); x.X = p.getLocation().getBlockX(); x.Y = p.getLocation().getBlockY(); x.Z = p.getLocation().getBlockZ(); x.medidas(); x.construir(); for (Player q : ps) presenta(q); arranca(); return; }
        x.w = x.mundo(); if (x.w == null) { modo = null; estado = E.NADA; throw new IllegalStateException("El mundo de los modos no está cargado: reinicia el servidor"); } x.X = d.i * 3000; x.Z = 0; x.medidas();
        for (Player p : ps) { guarda(p); p.getInventory().clear(); limpiaJugador(p); }
        x.obra = new java.util.TreeMap<>(); acaba(d.id); if (x.conPaisaje()) Ambiente.pinta(x, ajuste("amb", "auto").equals("auto") ? d.amb : ajuste("amb", "auto")); x.marco(); x.construir(); var obra = x.obra; x.obra = null;
        Location c = new Location(x.w, x.X + x.acx + .5, x.Y + 6, x.Z + x.acz + .5), v = c.clone().add(-(Math.min(x.ax, 40) + 16), 16, -(Math.min(x.az, 40) + 16)); v.setDirection(U.dir(v, c));
        for (Player p : ps) { p.setGameMode(GameMode.SPECTATOR); p.leaveVehicle(); p.teleportAsync(v).thenRun(() -> Bukkit.getScheduler().runTask(pl, () -> deVuelta(p))); p.setPlayerTime(d.hora, false); presenta(p); }
        // Primero se cargan los trozos de mundo en segundo plano; así el servidor no se congela.
        Set<Long> tr = new HashSet<>(); for (var q : capas(obra)) for (long k : q.keySet()) tr.add(Modo.k((int) (k >> 32) >> 4, (int) k >> 4)); for (int i = -x.carga(); i <= x.carga(); i++) for (int j = -x.carga(); j <= x.carga(); j++) tr.add(Modo.k((x.X >> 4) + i, (x.Z >> 4) + j)); final int[] faltan = { tr.size() }; tickets(x, tr, faltan);
        // La arena se levanta por capas a la vista del jugador.
        List<Map<Long, BlockData>> capas = new ArrayList<>(obra.values()); List<Integer> ys = new ArrayList<>(obra.keySet()); int total = 0; for (var q : capas) total += q.size();
        final int porTick = Math.max(2500, total / 45); final int[] i = { 0 }; final java.util.Iterator<?>[] it = { null }; final int bloques = total; final long[] hora = { System.currentTimeMillis(), 0 };
        cada(1, 1200, t -> {
            if (t % 4 == 0) { double f = .5 * (tr.size() - faltan[0]) / Math.max(1, tr.size()) + .5 * Math.min(faltan[0] > 0 ? 0 : capas.isEmpty() ? 1 : (double) i[0] / capas.size(), t / (segunda ? 25.0 : 45.0)); int q = (int) (f * 24); avance = f; pintaHud(); for (Player p : jugs()) if (!Red.tiene(p)) barraAccion(p, grad("<bold>" + est(x.textoObra()) + "</bold> " + "▌".repeat(q)) + "<dark_gray>" + "▌".repeat(24 - q)); }
            if (faltan[0] > 0 && t < 600) return true; if (hora[1] == 0) hora[1] = System.currentTimeMillis();
            int n = 0;
            while (n < porTick && i[0] < capas.size()) {
                if (it[0] == null) it[0] = capas.get(i[0]).entrySet().iterator();
                int y = ys.get(i[0]);
                while (it[0].hasNext() && n < porTick) { @SuppressWarnings("unchecked") var e = (Map.Entry<Long, BlockData>) it[0].next(); long k = e.getKey(); x.w.getBlockAt((int) (k >> 32), y, (int) k).setBlockData(e.getValue(), false); n++; }
                if (!it[0].hasNext()) { it[0] = null; i[0]++; }
            }
            if (t % 4 == 0) U.son(v, "block.amethyst_block.place", 1, .6 + t * .012);
            if (i[0] < capas.size() || t < (segunda ? 25 : 45)) return true;
            pl.getLogger().info("[LiveTok] Arena de " + d.n + ": " + bloques + " bloques · " + tr.size() + " trozos en " + (hora[1] - hora[0]) + " ms · obra en " + (System.currentTimeMillis() - hora[1]) + " ms");
            for (Player p : jugs()) entra(p);
            arranca(); return false;
        });
    }
    private static java.util.Collection<Map<Long, BlockData>> capas(java.util.TreeMap<Integer, Map<Long, BlockData>> o) { return o.values(); }
    private void tickets(Modo x, Set<Long> tr, int[] faltan) {
        for (long k : tr) x.w.getChunkAtAsync((int) (k >> 32), (int) k).whenComplete((c, e) -> { faltan[0]--; if (e != null) pl.getLogger().warning("Trozo: " + e); if (c != null && modo == x) { c.fija(); x.trozos.add(c); } });
    }
    void presenta(Player p) {
        tituloVivo(p, txt("titulo").toUpperCase(), "<white>" + est(txt("objetivo")) + "</white>", 70);
        U.sonP(p, "entity.player.levelup", 1, .7); U.sonP(p, "block.beacon.activate", 1, 1.4);
    }
    void entra(Player p) {
        if (modo == null) return;
        // Siempre: quien salió y volvió mientras se construía ya recuperó lo suyo y hay que guardarlo otra vez.
        if (!modo.mundoReal()) guarda(p); if (!esta(p)) dentro.add(p.getUniqueId());
        if (!modo.mundoReal()) { limpiaJugador(p); p.setGameMode(modo.creativo() ? GameMode.CREATIVE : GameMode.SURVIVAL); p.getInventory().clear(); p.setPlayerTime(modo.d.hora, false); if (!modo.creativo()) { p.setAllowFlight(true); p.setFlying(false); } lleva(p, modo.inicio()); }
        modo.equipar(p); hud = ""; pintaBarra(); if (Red.tiene(p)) return; if (barra != null) p.showBossBar(barra); if (tabla != null) p.setScoreboard(tabla);
    }
    void arranca() {
        estado = E.JUGANDO; modo.t = 0;
        barra = BossBar.bossBar(Component.empty(), 0f, BossBar.Color.PURPLE, BossBar.Overlay.PROGRESS);
        tabla = Bukkit.getScoreboardManager().getNewScoreboard(); obj = tabla.registerNewObjective("modo", io.livetok.mc.scoreboard.Criteria.DUMMY, U.mm(grad("<bold>" + txt("titulo").toUpperCase() + "</bold>")));
        obj.setDisplaySlot(DisplaySlot.SIDEBAR); try { obj.numberFormat(io.livetok.mc.text.NumberFormat.blank()); } catch (Throwable e) { /* 1.20.3+ */ }
        for (Player p : jugs()) { if (modo.mundoReal()) modo.equipar(p); if (Red.tiene(p)) continue; p.showBossBar(barra); p.setScoreboard(tabla); }
        pintaBarra(); pintaTabla(); modo.empezar();
    }
    /** Termina el modo: borra la arena y devuelve a cada jugador su sitio y su inventario. */
    void parar(boolean salir) {
        if (modo == null) return; Modo x = modo; estado = E.NADA;
        for (BukkitTask t : tareas) t.cancel(); tareas.clear();
        try { x.terminar(); } catch (Throwable e) { pl.getLogger().warning("Modo: " + e); }
        fx.estelar.corta(); limpiaEntidades(); cola.clear(); burbuja.clear();
        for (UUID u : dentro) { Player p = Bukkit.getPlayer(u); if (p == null) continue; if (barra != null) p.hideBossBar(barra); p.setScoreboard(Bukkit.getScoreboardManager().getMainScoreboard()); p.resetPlayerTime(); p.resetPlayerWeather(); p.clearTitle(); Red.manda(p, "fin", new JsonObject());
            if (x.d != null && !x.mundoReal() && salir) { devuelve(p); if (p.getGameMode() == GameMode.SURVIVAL || p.getGameMode() == GameMode.ADVENTURE) { p.setFlying(false); p.setAllowFlight(false); } }
            if (x.d != null && !salir) p.setWorldBorder(null); }
        if (x.d != null && !x.mundoReal()) borra(x);
        barra = null; tabla = null; obj = null; modo = null; estado = E.NADA; cuenta = -1; dentro.clear(); hud = "";
    }
    /** Opciones que se pueden dar como números sueltos: «/lt bedrockbox 11 9». */
    public String[] medidas(String id) { return switch (id) { case "caja" -> new String[] { "ancho", "alto" }; case "tntbox" -> new String[] { "capas", "minutos" }; case "supervivencia", "caos" -> new String[] { "minutos" }; default -> { Def d = defs.get(id); yield d == null ? new String[0] : d.op.keySet().stream().filter(k -> !k.equals("meta") && !k.equals("tiempo")).toArray(String[]::new); } }; }
    public boolean activo() { return modo != null && modo.d != null; }
    public String actual() { return activo() ? modo.d.id : ""; }
    public void apagar() { parar(true); for (String s : new ArrayList<>(borrando.keySet())) acaba(s); }
    /** Borra la arena poco a poco para que el servidor no se trabe. */
    private final Map<String, IntPredicate> borrando = new HashMap<>();
    private void acaba(String id) { IntPredicate f = borrando.remove(id); if (f != null) f.test(Integer.MAX_VALUE); }
    private void borra(Modo x) {
        int[] q = x.limites(); World w = x.w; int bajo = Math.max(q[1], w.getMinHeight()), alto = Math.min(q[4], w.getMaxHeight() - 1); if (q[0] > q[3] || bajo > alto) { suelta(x); return; } int[] c = { q[0] >> 4, q[2] >> 4 };
        IntPredicate f = ms -> { long fin = ms == Integer.MAX_VALUE ? Long.MAX_VALUE : System.nanoTime() + ms * 1000000L; while (c[0] <= q[3] >> 4) { while (c[1] <= q[5] >> 4) { w.vacia(c[0], c[1]++, q[0], bajo, q[2], q[3], alto, q[5]); if (System.nanoTime() > fin) return true; } c[1] = q[2] >> 4; c[0]++; } return false; };
        String id = x.d.id; acaba(id); borrando.put(id, f); if (!pl.isEnabled()) return;
        BukkitTask[] h = { null }; h[0] = Bukkit.getScheduler().runTaskTimer(pl, () -> { if (borrando.get(id) != f) { h[0].cancel(); return; } if (!f.test(18)) { borrando.remove(id); h[0].cancel(); suelta(x); } }, 2L, 1L);
    }
    private void suelta(Modo x) { for (io.livetok.mc.Chunk c : x.trozos) if (modo == null || !modo.trozos.contains(c)) c.suelta(); x.trozos.clear(); }
    public List<String> ids() { return new ArrayList<>(defs.keySet()); }
    public List<String> efectos() { List<String> l = new ArrayList<>(); if (modo != null && modo.d != null) l.addAll(modo.d.ef); l.addAll(comunes.keySet()); l.addAll(mobs.keySet()); return l; }

    // ------------------------------------------------------------------ latido
    void latido() {
        tick++;
        if (modo == null) return;
        if (modo.d == null) { sacaCola(); if (tick % 40 == 0) ents.removeIf(e -> !e.isValid()); if (cola.isEmpty() && modelos.isEmpty() && tareas.isEmpty() && tnts.isEmpty() && modo.t++ > 200) { ents.clear(); modo = null; estado = E.NADA; } else if (!cola.isEmpty() || !modelos.isEmpty()) modo.t = 0; return; }
        if (jug() == null) return; // nadie dentro: en pausa
        if (estado != E.JUGANDO && !modo.mundoReal()) for (Player p : jugs()) if (p.getWorld() == modo.w && p.getGameMode() != GameMode.SPECTATOR && p.getLocation().getY() < modo.limite()) lleva(p, modo.inicio());
        if (estado == E.JUGANDO) {
            modo.t++;
            for (Player p : jugs()) {
                if (!modo.mundoReal() && p.getWorld() != modo.w) { if (modo.t % 40 == 0) lleva(p, modo.inicio()); continue; }
                if (!modo.mundoReal()) { if (p.isFlying() && !modo.creativo() && !vuela(p)) p.setFlying(false); if (p.getLocation().getY() < modo.limite() && !modo.viajando(p)) { p.setFallDistance(0); modo.caer(p); } if (tick % 20 == 0) { p.setFoodLevel(20); p.setSaturation(5); } }
                if (protegido(p) && tick % 4 == 0) for (int i = 0; i < 10; i++) { double a = tick * .15 + i * .63, h = 1 + Math.sin(tick * .1 + i) * .9; U.par(p.getLocation().add(Math.cos(a) * 1.1, h, Math.sin(a) * 1.1), "end_rod", 1, 0, 0); }
            }
            try { modo.tick(); if (modo != null && modo.t % 20 == 0) modo.segundo(); } catch (Throwable e) { pl.getLogger().aviso("Modo", e); }
            if (modo == null || estado != E.JUGANDO) return;
            contar(); sacaCola();
        }
        if (tick % 5 == 0) pintaHud(); if (tick % 10 == 0) { pintaBarra(); }
        if (tick % 20 == 0) { pintaTabla(); ents.removeIf(e -> !e.isValid()); }
    }
    boolean vuela(Player p) { return modo.agua() ? false : vuelo.contains(p.getUniqueId()); }
    final Set<UUID> vuelo = new HashSet<>();
    int sueltos() { int n = 0; for (Modelo x : modelos) if (!x.fijo) n++; return n; }
    void sacaCola() { for (int i = 0; i < 3 && !cola.isEmpty() && modo != null && estado == E.JUGANDO; i++) { if (sueltos() > 14 || ents.size() > 900) return; String[] c = cola.poll(); if (!apunta(c[3])) continue; lanza(c[0], Integer.parseInt(c[1]), c[2]); } }

    /** Sin ningún modo en marcha, cada regalo cae sobre quien lo recibe aunque el anterior fuera para otro. */
    private boolean apunta(String quien) {
        if (modo == null || modo.d != null || quien.isEmpty()) return true; Player p = Bukkit.getPlayer(UUID.fromString(quien)); if (p == null || !p.isOnline()) return false;
        modo.w = p.getWorld(); modo.X = p.getLocation().getBlockX(); modo.Y = p.getLocation().getBlockY(); modo.Z = p.getLocation().getBlockZ(); dentro.clear(); dentro.add(p.getUniqueId()); return true;
    }

    /** Cuenta atrás de la victoria: empieza cuando el modo está cumplido y se corta si deja de estarlo. */
    void contar() {
        boolean ok = modo.listo();
        if (!ok) { if (cuenta >= 0) { cuenta = -1; for (Player p : jugs()) { titulo(p, "<#ff5555><bold>✖</bold>", "<gray>" + est("faltaban " + num + " segundos"), 0, 30, 10); U.sonP(p, "block.note_block.bass", 1, .6); U.sonP(p, "entity.villager.no", .7, .8); } } return; }
        int s = Math.max(0, op("tiempo") + extra);
        if (cuenta < 0) { if (s == 0) { ganar(); return; } num = s; cuenta = 0; cuentaTotal = s; }
        if (cuenta == 0) {
            if (num <= 0) { cuenta = -1; ganar(); return; }
            boolean fin = num <= 3; String c = num > 6 ? "#7dff8a" : num > 3 ? "#ffe45e" : "#ff5a5a";
            for (Player p : jugs()) { titulo(p, "<" + c + "><bold>" + num + "</bold>", "<white>" + est(txt("cuenta")), 0, fin ? 46 : 21, 4); if (fin) { U.sonP(p, "entity.warden.heartbeat", 1.6, .8 + (3 - num) * .25); U.sonP(p, "block.note_block.basedrum", 1, .6); } else U.sonP(p, "block.note_block.pling", .8, .8 + (cuentaTotal - num) * .05); }
            cuenta = fin ? 45 : 20; num--;
        }
        cuenta--;
        if (tick % 2 == 0) for (Player p : jugs()) { double a = tick * .25; for (int i = 0; i < 2; i++) U.polvo(p.getLocation().add(Math.cos(a + i * Math.PI) * 1.3, .2 + (tick % 24) / 12.0, Math.sin(a + i * Math.PI) * 1.3), U.color(i == 0 ? c1() : c2()), 1.3, 1, 0); }
    }

    void ganar() {
        if (estado != E.JUGANDO) return; estado = E.GANADO; victorias++; cuenta = -1; extra = 0; int meta = op("meta"), v = modo.gano(victorias); boolean fin = meta > 0 && v >= meta; String tg = modo.textoGana();
        pl.getLogger().info("[LiveTok] WIN " + modo.d.id + " " + victorias); Red.ronda(true);
        String s = fin ? "<white>" + est("meta de " + meta + " victorias cumplida") : "<white>" + est("victorias") + " " + grad("<bold>" + v + (meta > 0 ? "/" + meta : "") + "</bold>");
        for (Player p : jugs()) { tituloVivo(p, tg == null ? txt("gana") : tg, s, fin ? 120 : 70); U.sonP(p, "ui.toast.challenge_complete", 1, 1); U.sonP(p, "entity.player.levelup", 1, 1); }
        Player j = jug(); if (j != null) fx.celebra(j.getLocation(), fin ? 14 : 7);
        luego(fin ? 150 : 85, () -> { if (fin) { victorias = 0; modo.metaCumplida(); } reinicia(); });
    }
    void perder() {
        if (estado != E.JUGANDO) return; estado = E.PERDIDO; derrotas++; cuenta = -1; extra = 0;
        pl.getLogger().info("[LiveTok] LOSE " + modo.d.id + " " + derrotas); Red.ronda(false);
        for (Player p : jugs()) { titulo(p, "<gradient:#ff6b6b:#a30000><bold>" + txt("pierde") + "</bold></gradient>", "<gray>" + est("derrotas " + derrotas), 0, 45, 12); U.sonP(p, "entity.wither.death", .5, 1.4); U.sonP(p, "block.anvil.land", .5, .6); p.setHealth(20); p.setFireTicks(0); }
        luego(modo.pausaPerder(), this::reinicia);
    }
    /** Quita una vida; true si se acabaron (y la ronda se pierde). */
    boolean pierdeVida(String motivo) {
        if (op("vidas") <= 0) return false; vidas--;
        for (Player p : jugs()) { titulo(p, "<#ff5a5a><bold>" + "❤".repeat(U.lim(vidas, 0, 12)) + "</bold>", "<gray>" + est(motivo), 0, 25, 8); U.sonP(p, "entity.player.hurt", 1, .8); }
        if (vidas <= 0) { perder(); return true; } return false;
    }
    void reinicia() {
        if (modo == null) return; for (BukkitTask t : tareas) t.cancel(); tareas.clear(); fx.estelar.corta(); vidas = op("vidas"); cuenta = -1; burbuja.clear();
        try { modo.reiniciar(); } catch (Throwable e) { pl.getLogger().aviso("Reinicio", e); }
        if (modo == null) return; modo.t = 0; estado = E.JUGANDO; if (!modo.mundoReal()) for (Player p : jugs()) { limpiaJugador(p); if (!modo.creativo()) p.setAllowFlight(true); lleva(p, modo.inicio()); p.getInventory().clear(); modo.equipar(p); }
        modo.empezar(); for (Player p : jugs()) titulo(p, "", "<white>" + est(txt("objetivo")), 5, 40, 10);
    }

    // ------------------------------------------------------------------ textos en pantalla
    void titulo(Player p, String t, String s, int in, int stay, int out) { if (Red.tiene(p)) { Red.titulo(p, tema(t, true), s, in, stay, out); return; } p.showTitle(Title.title(U.mm(tema(t, true)), U.mm(s), Title.Times.times(java.time.Duration.ofMillis(in * 50L), java.time.Duration.ofMillis(stay * 50L), java.time.Duration.ofMillis(out * 50L)))); }
    /** Título con el degradado en movimiento y las letras entrando una a una. */
    void tituloVivo(Player p, String s, String sub, int ticks) {
        String x = U.limpia(s); if (Red.tiene(p)) { Red.tituloVivo(p, x, sub, c1(), c2(), fuente(), ticks); return; }
        cada(2, ticks, t -> {
            if (!p.isOnline()) return false; int n = Math.min(x.length(), 1 + t); double f = Math.sin(t * .09) * .98;
            titulo(p, String.format(java.util.Locale.ROOT, "<gradient:%s:%s:%s:%.2f><bold>%s</bold></gradient>", c1(), "#ffffff", c2(), f, x.substring(0, n)), n < x.length() ? "" : sub, 0, 12, 12);
            if (t < x.length() * 1 && t % 2 == 0) U.sonP(p, "block.note_block.hat", .5, 1.4); return true;
        });
    }
    /** Aviso de regalo: «Ana ➜ 5 TNT» con los colores del modo. */
    void aviso(String by, String que) {
        String q = by.isEmpty() ? "" : by; if (!q.isEmpty()) { ultimos.addFirst("<" + c1() + ">" + recorta(q, 14) + "</" + c1() + "> <gray>" + recorta(que, 18)); while (ultimos.size() > 4) ultimos.removeLast(); }
        if (modo.d == null && q.isEmpty()) return;
        String pl = modo.d == null ? "{quien} ➜ {que}" : txt("regalo"), s = "<white>" + pl.replace("{quien}", grad("<bold>" + (q.isEmpty() ? "LiveTok" : q) + "</bold>")).replace("{que}", "<white>" + que + "</white>").replace("➜", "<gray>➜</gray>");
        for (Player p : jugs()) { if (Red.tiene(p)) { if (modo.d == null || !ajuste("avisos", "titulo").equals("no")) Red.aviso(p, q.isEmpty() ? "LiveTok" : q, que, c1(), c2()); } else if (cuenta >= 0 || modo.d != null && ajuste("avisos", "titulo").equals("barra")) p.sendActionBar(U.mm(s)); else if (modo.d == null || !ajuste("avisos", "titulo").equals("no")) titulo(p, "", s, 2, 34, 8); U.sonP(p, "entity.experience_orb.pickup", .7, 1.3); }
    }
    static String recorta(String s, int n) { return s.length() > n ? s.substring(0, n - 1) + "…" : s; }
    String hud = ""; double avance;
    /** Estado del modo para la pantalla propia de quien lleva el mod: solo se manda cuando cambia. */
    void pintaHud() {
        if (modo == null || modo.d == null || estado == E.NADA) return; JsonObject o = new JsonObject(); o.addProperty("id", modo.d.id); o.addProperty("n", txt("titulo")); o.addProperty("ic", modo.d.ic); o.addProperty("c1", c1()); o.addProperty("c2", c2()); o.addProperty("e", modo.estado()); o.addProperty("p", Math.round(U.lim(modo.progreso(), 0, 1) * 200) / 200.0);
        o.addProperty("c", cuenta >= 0 ? num + 1 : -1); o.addProperty("ct", cuentaTotal); o.addProperty("v", victorias); o.addProperty("m", op("meta")); o.addProperty("d", derrotas); o.addProperty("vi", op("vidas") > 0 ? vidas : -1); o.addProperty("obra", estado == E.OBRA ? Math.round(avance * 50) / 50.0 : -1); if (estado == E.OBRA) o.addProperty("ob", modo.textoObra());
        List<String> l = new ArrayList<>(); modo.lineas(l); JsonArray f = new JsonArray(); for (String s : l) f.add(s); o.add("f", f); String s = o.toString(); if (s.equals(hud)) return; hud = s; for (Player p : jugs()) Red.manda(p, "hud", o);
    }
    void barraAccion(Player p, String s) { p.sendActionBar(U.mm(s)); }
    void pintaBarra() {
        if (barra == null || modo == null) return; double f = cuenta >= 0 && cuentaTotal > 0 ? (double) num / cuentaTotal : U.lim(modo.progreso(), 0, 1);
        String s = cuenta >= 0 ? "<bold>" + est("aguanta") + "</bold> <white>" + num : modo.estado();
        barra.name(U.mm(grad("<bold>" + est(txt("titulo")) + "</bold>") + " <dark_gray>│</dark_gray> <white>" + s)); barra.progress((float) f); barra.color(cuenta >= 0 ? BossBar.Color.RED : colorBarra());
    }
    BossBar.Color colorBarra() { Color c = U.color(c1()); int r = c.getRed(), g = c.getGreen(), b = c.getBlue(); return r > 200 && g > 190 ? (b > 200 ? BossBar.Color.WHITE : BossBar.Color.YELLOW) : r > 200 && b > 150 ? BossBar.Color.PINK : r > 200 ? BossBar.Color.YELLOW : g > 200 && b > 200 ? BossBar.Color.BLUE : g > 200 ? BossBar.Color.GREEN : BossBar.Color.PURPLE; }
    int filas;
    void pintaTabla() {
        if (obj == null || modo == null) return; List<String> l = new ArrayList<>(); l.add("");
        modo.lineas(l); int meta = op("meta"); l.add(dato("victorias", victorias + (meta > 0 ? "<gray>/" + meta : ""))); if (op("vidas") > 0) l.add(dato("vidas", "<#ff5a5a>" + (vidas <= 8 ? "❤".repeat(Math.max(0, vidas)) : vidas + " ❤"))); else if (derrotas > 0) l.add(dato("derrotas", "" + derrotas));
        if (!ultimos.isEmpty()) { l.add(" "); l.addAll(ultimos); }
        obj.displayName(U.mm(grad("<bold>" + txt("titulo").toUpperCase() + "</bold>")));
        for (int i = 0; i < Math.max(filas, l.size()); i++) { String k = "§" + Integer.toHexString(i % 16) + "§r"; if (i >= l.size()) { tabla.resetScores(k); continue; } var s = obj.getScore(k); s.setScore(l.size() - i); try { s.customName(U.mm(l.get(i))); } catch (Throwable e) { /* 1.20.4+ */ } }
        filas = l.size();
    }
    String dato(String k, Object v) { return "<" + c2() + ">▪</" + c2() + "> <gray>" + est(k) + " <white>" + v; }

    // ------------------------------------------------------------------ piezas
    interface Paso { boolean sigue(int t); }
    void cada(int cada, int max, Paso f) {
        BukkitTask[] h = new BukkitTask[1]; int[] t = { 0 };
        h[0] = Bukkit.getScheduler().runTaskTimer(pl, () -> { boolean ok = false; try { ok = f.sigue(t[0]); } catch (Throwable e) { pl.getLogger().aviso("Animación", e); } t[0] += cada; if (!ok || t[0] > max) { h[0].cancel(); tareas.remove(h[0]); } }, 1L, cada);
        tareas.add(h[0]);
    }
    void luego(int ticks, Runnable r) { String q = modo != null && modo.d == null && dentro.size() == 1 ? dentro.iterator().next().toString() : ""; BukkitTask[] h = new BukkitTask[1]; h[0] = Bukkit.getScheduler().runTaskLater(pl, () -> { tareas.remove(h[0]); try { apunta(q); r.run(); } catch (Throwable e) { pl.getLogger().aviso("Tarea", e); } }, Math.max(1, ticks)); tareas.add(h[0]); }
    <T extends Entity> T marca(T e) { e.addScoreboardTag("livetok"); ents.add(e); return e; }
    void nombra(Entity e, String by) { if (by == null || by.isEmpty()) return; e.customName(U.mm(grad("<bold>" + U.limpia(by) + "</bold>"))); e.setCustomNameVisible(true); }
    TextDisplay cartel(Location l, String s, double esc) {
        return marca(l.getWorld().spawn(l, TextDisplay.class, e -> { e.text(U.mm(s)); e.setBillboard(Display.Billboard.CENTER); e.setBackgroundColor(Color.fromARGB(0, 0, 0, 0)); e.setShadowed(true); e.setPersistent(false); e.setBrightness(new Display.Brightness(15, 15)); e.setViewRange(6f); e.setLineWidth(600);
            e.setTransformation(new Transformation(new Vector3f(), new AxisAngle4f(), new Vector3f((float) esc), new AxisAngle4f())); }));
    }
    static final Transformation tr(double x, double y, double z, double s, double giro) { return new Transformation(new Vector3f((float) x, (float) y, (float) z), new AxisAngle4f((float) giro, .6f, .7f, .3f), new Vector3f((float) s), new AxisAngle4f()); }
    /** Cubo suelto que sale volando y desaparece. */
    void escombro(Location l, BlockData b, Location desde) {
        if (ents.size() > 700) return; Vector v = U.dir(desde, l).multiply(U.r(1.5, 4)); double s = U.r(.3, .6);
        BlockDisplay e = marca(l.getWorld().spawn(l, BlockDisplay.class, q -> { q.setBlock(b); q.setPersistent(false); q.setTransformation(tr(-.3, -.3, -.3, .6, 0)); }));
        luego(2, () -> { e.setInterpolationDelay(0); e.setInterpolationDuration(8); e.setTransformation(tr(v.getX(), Math.abs(v.getY()) + U.r(1, 3), v.getZ(), s, 3)); });
        luego(11, () -> { e.setInterpolationDelay(0); e.setInterpolationDuration(10); e.setTransformation(tr(v.getX() * 1.7, -4, v.getZ() * 1.7, .05, 6)); }); luego(22, e::remove);
    }
    TNTPrimed tnt(Location l, String by, int mecha, double fuerza, String tipo) {
        TNTPrimed e = marca(l.getWorld().spawn(l, TNTPrimed.class)); e.setFuseTicks(mecha); e.setYield(0); e.setPersistent(false); nombra(e, by); tnts.put(e.getUniqueId(), new Object[] { by, fuerza, tipo }); return e;
    }
    FallingBlock cae(Location l, String b) { return cae(l, U.b(b)); }
    FallingBlock cae(Location l, BlockData b) { FallingBlock f = (FallingBlock) marca(l.getWorld().spawnFallingBlock(l, b)); f.setDropItem(false); f.setPersistent(false); f.setHurtEntities(false); return f; }
    void limpiaEntidades() {
        for (Modelo x : new ArrayList<>(modelos)) x.quitar(); for (Entity e : new ArrayList<>(ents)) if (!(e instanceof Player)) e.remove(); ents.clear(); tnts.clear(); fx.restaura();
        if (modo != null && modo.d != null && !modo.mundoReal()) for (Entity e : modo.w.getEntities()) if (!(e instanceof Player) && Math.abs(e.getLocation().getX() - modo.X) < 1500) e.remove();
    }
    void boom(Location l, double r, String by, String tipo) {
        Red.bola(l, r, r > 4 ? 26 : 16, tipo.equals("falsa") ? "#ffffff" : "#ff8a2e"); if (r > 2) Red.onda(l, r * 1.7, 12, "#ffd9a8"); for (Player p : l.getWorld().getPlayers()) { double q = p.getLocation().distance(l), f = r * .22 * (1 - q / (r * 5 + 6)); if (f > .05) Red.sacude(p, Math.min(2.2, f), (int) (6 + r * 2)); }
        U.par(l, r > 4 ? "explosion_emitter" : "explosion", r > 4 ? 2 : 4, .6, 0); U.par(l, "large_smoke", (int) (10 + r * 5), r * .3, .03); U.son(l, "entity.generic.explode", 1.6, U.r(.8, 1.1));
        if (tipo.equals("falsa")) { U.par(l, "firework", 40, .3, .2); U.son(l, "entity.firework_rocket.twinkle", 1, 1); return; }
        if (modo != null) modo.revienta(l, r, by);
    }

    // ------------------------------------------------------------------ eventos
    boolean mio(World w) { return w != null && Mundos.nuestro(w.h); }
    @EventHandler public void explota(io.livetok.mc.event.entity.EntityExplodeEvent e) {
        Object[] q = e.getEntity() == null ? null : tnts.remove(e.getEntity().getUniqueId());
        if (q != null) { e.blockList().clear(); e.setCancelled(true); boom(e.getEntity().getLocation().add(0, .4, 0), (Double) q[1], (String) q[0], (String) q[2]); return; }
        if (modo != null && modo.d != null && (e.getEntity() != null && ents.contains(e.getEntity()) || e.getLocation().getWorld() == modo.w && !modo.mundoReal()) && modo.explosion(e.getEntity(), e.getLocation())) { e.setCancelled(true); return; }
        if (mio(e.getLocation().getWorld())) { e.blockList().clear(); if (modo != null && e.getEntity() != null && ents.contains(e.getEntity())) modo.impacto(e.getLocation(), 2.6, ""); }
    }

    @EventHandler(priority = EventPriority.HIGH) public void romper(io.livetok.mc.event.block.BlockBreakEvent e) {
        if (fx.temp.containsKey(e.getBlock())) { e.setCancelled(true); if (e.getBlock().getType() == Material.COBWEB) { Block b = e.getBlock(); luego(1, () -> fx.saca(b)); } return; }
        if (modo == null || modo.d == null || modo.mundoReal() && !(modo instanceof Modos4.Borde)) { if (mio(e.getBlock().getWorld()) && !e.getPlayer().isOp()) e.setCancelled(true); return; }
        if (!esta(e.getPlayer())) { if (mio(e.getBlock().getWorld())) e.setCancelled(true); return; }
        if (estado != E.JUGANDO || !modo.rompe(e.getPlayer(), e.getBlock())) { if (!modo.mundoReal()) e.setCancelled(true); return; }
        modo.roto(e.getPlayer(), e.getBlock());
    }
    @EventHandler(priority = EventPriority.HIGH) public void poner(io.livetok.mc.event.block.BlockPlaceEvent e) {
        if (!mio(e.getBlock().getWorld())) return; if (modo == null || modo.d == null || !esta(e.getPlayer()) || estado != E.JUGANDO || !modo.pone(e.getPlayer(), e.getBlock())) { e.setCancelled(true); return; }
        modo.y2 = Math.max(modo.y2, e.getBlock().getY()); modo.puesto(e.getPlayer(), e.getBlock());
    }
    @EventHandler public void cambia(io.livetok.mc.event.entity.EntityChangeBlockEvent e) {
        if (!mio(e.getBlock().getWorld())) return; if (modo == null) { e.setCancelled(true); return; }
        if (e.getEntity() instanceof FallingBlock f) { if (!modo.aterriza(f, e.getBlock())) { e.setCancelled(true); f.remove(); } else modo.y2 = Math.max(modo.y2, e.getBlock().getY()); } else e.setCancelled(true);
    }
    @EventHandler(priority = EventPriority.HIGH) public void danio(io.livetok.mc.event.entity.EntityDamageEvent e) {
        if (modo != null && modo.d == null && e.getEntity() instanceof Player p && protegido(p)) { e.setCancelled(true); return; }
        if (modo == null || modo.d == null) return;
        if (e.getEntity() instanceof Player p && esta(p)) {
            String c = e.getCause().name();
            if (c.equals("CUSTOM") && !modo.mundoReal() || estado != E.JUGANDO) { e.setCancelled(true); return; }
            if (protegido(p)) { e.setCancelled(true); return; }
            if (!modo.mundoReal()) {
                if (!modo.danio(p, e)) { if (c.startsWith("ENTITY_ATTACK") || c.equals("PROJECTILE")) e.setDamage(.001); else e.setCancelled(true); return; }
                if (e.getFinalDamage() >= p.getHealth()) { e.setCancelled(true); p.setHealth(20); p.setFireTicks(0); modo.morir(p); }
            } else if (modo instanceof Modos4.Real r) r.frena(p, e, c); return;
        }
        if (mio(e.getEntity().getWorld()) && e.getCause().name().equals("SUFFOCATION")) e.setCancelled(true);
    }
    @EventHandler(priority = EventPriority.HIGHEST) public void danioDe(io.livetok.mc.event.entity.EntityDamageByEntityEvent e) {
        if (modo == null || modo.d == null || e.getEntity() instanceof Player || !ents.contains(e.getEntity())) return;
        Entity a = e.getDamager(); Player p = a instanceof Player q ? q : a instanceof io.livetok.mc.entity.Projectile x && x.getShooter() instanceof Player q ? q : null; modo.golpe(e.getEntity(), p, e);
    }
    @EventHandler public void muere(io.livetok.mc.event.entity.EntityDeathEvent e) { if (modo == null || e.getEntity() instanceof Player) return; if (ents.contains(e.getEntity())) { if (!modo.mundoReal()) { e.getDrops().clear(); e.setDroppedExp(0); } } if (modo.d != null && (ents.contains(e.getEntity()) || modo.mundoReal())) modo.muerto(e.getEntity(), e.getEntity().getKiller()); }
    public void muereJugador(Player p) { if (modo != null && modo.d != null && modo.mundoReal() && esta(p)) modo.morir(p); }
    public void renaceJugador(Player p) { if (modo != null && modo.d != null && !modo.mundoReal() && esta(p)) luego(3, () -> entra(p)); }
    /** En las arenas no se muere nunca; en tu mundo, solo si la opción «se puede morir» está puesta. */
    public boolean salvaDeMorir(Player p) {
        if (modo == null || modo.d == null || !esta(p) || modo.mundoReal() && !modo.inmortal()) return false;
        p.setHealth(20); p.setFireTicks(0); p.setFallDistance(0); U.par(p.getLocation().add(0, 1, 0), "totem_of_undying", 40, .4, .4); U.sonP(p, "item.totem.use", .7, 1.2);
        if (estado == E.JUGANDO && !modo.mundoReal()) modo.morir(p); else if (modo.mundoReal()) modo.salvado(p); return true;
    }
    public boolean guardaCosas(Player p) { return modo != null && modo.d != null && modo.mundoReal() && esta(p) && op("guardar") > 0; }
    public boolean juega(UUID u) { return modo != null && dentro.contains(u); }
    // ---------- control estelar ----------
    private static final String CONTROL = "livetok_control";
    /** El mando que lanza los ataques estelares donde miras. */
    public ItemStack control(Player p) {
        ItemStack i = U.it("echo_shard", 1, "<gradient:#7df9ff:#ff7ad9><bold>Control estelar</bold></gradient>"); var c = new net.minecraft.nbt.CompoundTag(); c.putInt(CONTROL, 0); i.h.set(net.minecraft.core.component.DataComponents.CUSTOM_DATA, net.minecraft.world.item.component.CustomData.of(c)); i.h.set(net.minecraft.core.component.DataComponents.MAX_STACK_SIZE, 1);
        if (Red.alDia(p)) i.h.set(net.minecraft.core.component.DataComponents.ITEM_MODEL, Mundos.id("control")); return i;
    }
    /** Clic derecho lanza el ataque elegido; agachado, pasa al siguiente. Devuelve si lo que lleva en la mano era el control. */
    public boolean usaControl(Player p, net.minecraft.world.item.ItemStack h) {
        var c = h.get(net.minecraft.core.component.DataComponents.CUSTOM_DATA); if (c == null) return false; var g = c.copyTag(); if (!g.contains(CONTROL)) return false; int n = Estelar.TODOS.size(), i = Math.floorMod(g.getIntOr(CONTROL, 0), n);
        if (!Mundos.manda(p)) { barraAccion(p, "<#ff6b6b>Solo quien puede usar /lt maneja el control estelar"); return true; }
        if (p.isSneaking()) { i = (i + 1) % n; g.putInt(CONTROL, i); h.set(net.minecraft.core.component.DataComponents.CUSTOM_DATA, net.minecraft.world.item.component.CustomData.of(g)); Estelar.Ataque a = Estelar.DATOS.get(Estelar.TODOS.get(i)); barraAccion(p, "<" + a.color() + "><bold>" + a.n() + "</bold> <gray>" + (i + 1) + "/" + n); U.sonP(p, "block.note_block.bit", .8, .8 + i * .12); return true; }
        if (modo != null && modo.d != null && (!esta(p) || estado != E.JUGANDO)) { barraAccion(p, "<gray>Espera a que empiece la partida"); return true; } if (fx.estelar.ocupado()) { barraAccion(p, "<gray>El control se está cargando"); return true; }
        if (modo == null) libre(List.of(p)); Location o = p.getEyeLocation(), l = o.clone(); Vector d = o.getDirection(); int k = 0; while (k++ < 128 && !l.getBlock().getType().isSolid()) l.add(d.getX() * .5, d.getY() * .5, d.getZ() * .5); if (k > 128) l = o.clone().add(U.plano(d).multiply(22)); else l.subtract(d.getX() * .5, d.getY() * .5, d.getZ() * .5);
        Estelar.Ataque a = Estelar.DATOS.get(Estelar.TODOS.get(i)); fx.estelar.lanza(Estelar.TODOS.get(i), 1, "", fx.suelo(l)); barraAccion(p, "<" + a.color() + "><bold>" + a.n() + "</bold>"); U.sonP(p, "block.beacon.power_select", 1, 1.4); return true;
    }
    public boolean usaBloque(Player p, Block b) { if (modo instanceof Modos3.OneBlock o && esta(p) && b.getType().name().endsWith("_BED")) { o.duerme(); return true; } return false; }
    public boolean golpeaCuadro(Player p, Entity e) { if (modo instanceof Modos2.Cuadros c && estado == E.JUGANDO && esta(p)) c.rompeCuadro(e, p); return true; }
    public boolean noSeBaja(Player p, Entity v) { return modo instanceof Modos4.Rieles r && estado == E.JUGANDO && esta(p) && r.esCarro(v); }
    @EventHandler public void proy(io.livetok.mc.event.entity.ProjectileHitEvent e) { if (modo != null && modo.d != null && !modo.mundoReal() && mio(e.getEntity().getWorld())) { modo.proyectil(e); if (e.getHitBlock() != null && e.getEntity() instanceof io.livetok.mc.entity.AbstractArrow a) luego(30, a::remove); } }
    @EventHandler public void clic(io.livetok.mc.event.player.PlayerInteractEvent e) { if (modo != null && modo.d != null && !modo.mundoReal() && esta(e.getPlayer()) && estado == E.JUGANDO) { modo.clic(e); } }
    @EventHandler public void clicE(io.livetok.mc.event.player.PlayerInteractEntityEvent e) { if (modo != null && modo.d != null && !modo.mundoReal() && esta(e.getPlayer()) && estado == E.JUGANDO && e.getHand() == io.livetok.mc.inventory.EquipmentSlot.HAND) if (modo.clicEntidad(e.getPlayer(), e.getRightClicked(), e.getPlayer().getInventory().getItemInMainHand())) e.setCancelled(true); }
    public void saleJugador(Player p) { if (modo != null && modo.d != null && !modo.mundoReal() && esta(p)) { if (barra != null) p.hideBossBar(barra); devuelve(p); p.setAllowFlight(false); p.setScoreboard(Bukkit.getScoreboardManager().getMainScoreboard()); } }
    public void llegaJugador(Player p) {
        Bukkit.getScheduler().runTaskLater(pl, () -> {
            if (!p.isOnline()) return;
            if (modo != null && modo.d != null && dentro.contains(p.getUniqueId())) { if (!modo.mundoReal()) { guarda(p); } if (estado != E.OBRA) entra(p); }
            else if (hayFicha(p)) { devuelve(p); p.setAllowFlight(p.getGameMode() == GameMode.CREATIVE); } else if (mio(p.getWorld())) p.teleport(Bukkit.getWorlds().get(0).getSpawnLocation());
        }, 10L);
    }
}