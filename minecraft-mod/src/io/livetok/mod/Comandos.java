package io.livetok.mod;
import java.util.*;
import com.mojang.brigadier.CommandDispatcher;
import com.mojang.brigadier.arguments.StringArgumentType;
import com.mojang.brigadier.suggestion.*;
import io.livetok.mc.*;
import io.livetok.mc.block.Block;
import io.livetok.mc.entity.*;
import io.livetok.mc.inventory.ItemStack;
import io.livetok.mc.potion.*;
import io.livetok.mc.util.Vector;
import net.minecraft.commands.*;
/** El comando /lt: lo usan LiveTok (por la consola remota) y el propio jugador. */
public final class Comandos {
    private Comandos() {}
    static final String P = "§d[LiveTok]§r "; private static final Random R = new Random();
    static final List<String> SUBS = List.of("ayuda", "lista", "parar", "reiniciar", "modo", "e", "limpiar", "version", "objetivo", "tnt", "mob", "jinete", "efecto", "quitarefectos", "dar", "curar", "comer", "rayo", "lluvia", "capa", "hora", "clima", "lanzar", "titulo", "barra", "decir", "caosya", "control", "cine");
    /** Nombres cortos y antiguos de los modos. */
    static final Map<String, String> ALIAS = new HashMap<>();
    static { String[] a = { "bedrockbox", "caja", "bedrock", "caja", "cajabedrock", "caja", "box", "caja", "arena", "arenero", "sandbox", "arenero", "sand", "arenero", "survival", "supervivencia", "chaos", "caos", "boxtnt", "tntbox", "tntworld", "tntbox", "mundotnt", "tntbox", "blockbreaker", "infinito", "barber", "barberia", "skyblock", "oneblock", "unbloque", "oneblock", "farm", "granja", "house", "casa", "sheep", "ovejas", "paint", "pintura", "king", "rey", "water", "acuatica", "frames", "cuadros", "fall", "caida", "colors", "colores", "platforms", "plataformas", "diamonds", "diamantes", "statue", "estatua", "ice", "hielo", "border", "borde", "rails", "rieles", "stairs", "escalera", "shooting", "tiro", "battle", "batalla", "pots", "vasijas", "race", "carrera", "wall", "muro", "tower", "torre", "shield", "escudo", "sky", "cielo" }; for (int i = 0; i < a.length; i += 2) ALIAS.put(a[i], a[i + 1]); }
    static final Map<String, String> SUCESOS = Map.ofEntries(Map.entry("meteor", "meteorito 1"), Map.entry("meteors", "meteorito 8"), Map.entry("tornado", "tornado 12"), Map.entry("earthquake", "terremoto 10"), Map.entry("blackhole", "agujero 8"), Map.entry("storm", "tormenta 14"), Map.entry("flood", "tsunami 1"), Map.entry("volcano", "volcan 10"), Map.entry("blizzard", "congelar 8"), Map.entry("ufo", "ovni 12"), Map.entry("portal", "gusano 1"), Map.entry("titan", "megacreeper 1"), Map.entry("zerog", "luna 12"), Map.entry("animals", "chicken 8"), Map.entry("nuke", "nuke 1"), Map.entry("jupiter", "megameteorito 1"), Map.entry("miracle", "misteriobueno 1"));

    static void registra(CommandDispatcher<CommandSourceStack> d) {
        d.register(Commands.literal("lt").requires(Commands.hasPermission(Commands.LEVEL_GAMEMASTERS)).executes(c -> hace(c.getSource(), "ayuda"))
            .then(Commands.argument("orden", StringArgumentType.greedyString()).suggests((c, b) -> sugiere(b)).executes(c -> hace(c.getSource(), StringArgumentType.getString(c, "orden")))));
    }
    private static java.util.concurrent.CompletableFuture<Suggestions> sugiere(SuggestionsBuilder b) {
        String s = b.getRemaining(); String[] a = s.split(" ", -1); int i = s.lastIndexOf(' ') + 1; SuggestionsBuilder q = b.createOffset(b.getStart() + i); String u = a[a.length - 1].toLowerCase(Locale.ROOT); List<String> l = new ArrayList<>(); var m = LiveTok.motor; if (m == null) return b.buildFuture();
        if (a.length == 1) { l.addAll(List.of("bedrockbox", "tntbox", "supervivencia", "caos", "arenero")); l.addAll(m.ids()); l.addAll(SUBS); }
        else if (a[0].equals("e")) { if (a.length == 2) l.addAll(m.efectos()); } else if (a[0].equals("modo") && a.length == 2) l.addAll(m.ids()); else if (a[0].equals("clima")) l.addAll(List.of("sol", "lluvia", "tormenta")); else if (a[0].equals("cine")) l.addAll(List.of("on", "off", "siempre")); else if (a[0].equals("hora")) l.addAll(List.of("dia", "mediodia", "noche", "medianoche"));
        else if (modo(a[0], m) != null || a[0].equals("modo")) l.addAll(List.of("iniciar", "parar", "reiniciar", "ganar", "perder", "ir"));
        for (String x : new LinkedHashSet<>(l)) if (x.startsWith(u)) q.suggest(x); return q.buildFuture();
    }
    private static String modo(String s, io.livetok.modos.Motor m) { s = s.toLowerCase(Locale.ROOT); if (m.ids().contains(s)) return s; String a = ALIAS.get(s); return a != null && m.ids().contains(a) ? a : null; }
    private static int hace(CommandSourceStack s, String orden) {
        try { String r = corre(orden, s.getPlayer() == null ? null : Bukkit.jugador(s.getPlayer())); if (r != null) { String t = P + r; s.sendSuccess(() -> ChatColor.texto(t), false); } return 1; }
        catch (IllegalArgumentException | IllegalStateException e) { s.sendSuccess(() -> ChatColor.texto(P + "§c" + e.getMessage()), false); return 0; }
        catch (Throwable e) { LiveTok.LOG.warn("Orden «{}»", orden, e); s.sendSuccess(() -> ChatColor.texto(P + "§cError: " + e), false); return 0; }
    }
    /** Orden que llega de LiveTok a través del Minecraft de un jugador: se ejecuta con sus permisos y la respuesta vuelve solo a él. Nula si no los tiene. En tu propio mundo mandas tú, aunque no tenga los trucos activados. */
    static String enviada(net.minecraft.server.level.ServerPlayer p, String orden) {
        CommandSourceStack s = p.createCommandSourceStack(); if (!Mundos.manda(Bukkit.jugador(p))) return null; if (Bukkit.S.isSingleplayerOwner(p.nameAndId())) s = s.withPermission(net.minecraft.server.permissions.LevelBasedPermissionSet.GAMEMASTER);
        StringBuilder b = new StringBuilder(); CommandSource o = new CommandSource() {
            @Override public void sendSystemMessage(net.minecraft.network.chat.Component c) { if (b.length() < 60000) b.append(b.isEmpty() ? "" : "\n").append(c.getString()); }
            @Override public boolean acceptsSuccess() { return true; } @Override public boolean acceptsFailure() { return true; } @Override public boolean shouldInformAdmins() { return false; }
        };
        Bukkit.S.getCommands().performPrefixedCommand(s.withSource(o), orden); return b.toString();
    }
    static List<Player> quien(Args a, Player yo) {
        String t = a.o("p", LiveTok.YO.objetivo()); List<Player> on = Bukkit.getOnlinePlayers(), o = new ArrayList<>(); if (on.isEmpty()) return o;
        if (t.equalsIgnoreCase("@r")) { o.add(on.get(R.nextInt(on.size()))); return o; } if (t.equalsIgnoreCase("@p") || t.equalsIgnoreCase("@s")) { o.add(yo != null ? yo : on.get(0)); return o; }
        if (!t.startsWith("@")) { Player p = Bukkit.getPlayerExact(t); if (p != null) { o.add(p); return o; } } o.addAll(on); return o;
    }
    static int lim(int v, int a, int b) { return Math.max(a, Math.min(b, v)); }
    static void avisa(Player p, String by, String que) { if (by == null || by.isEmpty()) return; if (Red.tiene(p)) Red.aviso(p, by, que, "#ff5edb", "#5ef2ff"); else p.sendActionBar(new io.livetok.mc.text.Component(ChatColor.texto("§d⚡ §f" + by + "§7 · §e" + que))); }
    static Location lado(Player p, double r, double alto) { double a = R.nextDouble() * 6.283, q = r * Math.sqrt(R.nextDouble()); return p.getLocation().add(Math.cos(a) * q, alto, Math.sin(a) * q); }

    /** Ejecuta una orden y devuelve la respuesta (nula si no hay nada que decir). */
    public static String corre(String orden, Player yo) {
        String[] v = orden.trim().split("\\s+"); String sub = v[0].toLowerCase(Locale.ROOT); Args a = new Args(v, 1); String by = a.o("by", ""); var m = LiveTok.motor; if (m == null) throw new IllegalStateException("El servidor todavía está arrancando");
        List<Player> ps = quien(a, yo); if (yo != null && !a.opt.containsKey("p") && LiveTok.YO.objetivo().equals("@a") && Bukkit.getOnlinePlayers().size() == 1) ps = List.of(yo);
        // Juegos de versiones anteriores: «arena tntbox build», «game chaos start»…
        if (sub.equals("game") || sub.equals("arena") && a.pos.size() > 0 && !a.s(0, "").matches("\\d+") && !esVerbo(a.s(0, ""))) { String k = a.s(0, ""), op = a.s(1, "start"); if (k.matches("stop|remove") || op.matches("stop|remove")) return m.activo() ? m.comando(new Args(new String[] { "parar" }, 0), ps) : limpiaViejo(yo, 24); if (k.equals("tp") || op.equals("tp")) return m.comando(new Args(new String[] { "ir" }, 0), ps); if (k.equals("reset") || op.equals("reset")) return m.comando(new Args(new String[] { "reiniciar" }, 0), ps); String id = modo(k, m); if (id == null) throw new IllegalArgumentException("Juego desconocido: " + k); return m.comando(new Args(new String[] { id, "start" }, 0), ps); }
        String id = modo(sub, m); if (id != null) return juego(id, a, ps, m);
        switch (sub) {
            case "ayuda": case "help": ayuda(yo); return yo == null ? "Usa /lt lista para ver los modos" : null;
            case "lista": return String.join(" ", m.ids());
            case "parar": case "stop": case "terminar": return m.comando(new Args(new String[] { "parar" }, 0), ps);
            case "reiniciar": case "reset": case "ganar": case "perder": case "ir": return m.comando(new Args(new String[] { sub }, 0), ps);
            case "modo": { String q = modo(a.s(0, ""), m); if (q != null) { a.pos.remove(0); return juego(q, a, ps, m); } return m.comando(a, ps); }
            case "e": return m.efecto(a, by, ps);
            case "clearbox": return m.efecto(new Args((m.actual().equals("arenero") ? "quitarfila 20" : "vaciar 20").split(" "), 0), by, ps);
            case "event": case "suceso": { String e = SUCESOS.get(a.s(0, "").toLowerCase(Locale.ROOT)); if (e == null) e = a.rest(0); return m.efecto(new Args(e.split(" "), 0), by, ps); }
            case "limpiar": case "limpia": return limpiaViejo(yo != null ? yo : ps.isEmpty() ? null : ps.get(0), lim(a.n(0, 24), 4, 64));
            case "version": return "LiveTok " + LiveTok.version() + " · mod · Minecraft " + Bukkit.S.getServerVersion() + " · " + CREDITO;
            case "info": { com.google.gson.JsonObject o = new com.google.gson.JsonObject(); o.addProperty("mod", LiveTok.version()); o.addProperty("mc", Bukkit.S.getServerVersion()); com.google.gson.JsonArray j = new com.google.gson.JsonArray(); for (Player p : Bukkit.getOnlinePlayers()) { com.google.gson.JsonObject x = new com.google.gson.JsonObject(); x.addProperty("n", p.getName()); x.addProperty("mod", Red.version(p) == null ? "" : Red.version(p)); j.add(x); } o.add("jugadores", j); return o.toString(); }
            case "objetivo": case "target": LiveTok.YO.cfg.addProperty("objetivo", a.s(0, "@a")); LiveTok.YO.guarda(); return "Objetivo: " + a.s(0, "@a");
            case "tnt": return m.efecto(new Args(new String[] { "tnt", "" + lim(a.n(0, 1), 1, 100) }, 0), by, ps);
            case "mob": { String t = a.s(0, "zombie"); if (LiveTok.mobType(t) == null) throw new IllegalArgumentException("Criatura desconocida: " + t); return m.efecto(new Args(new String[] { t, "" + lim(a.n(1, 1), 1, 40) }, 0), by, ps); }
            case "jinete": case "jockey": { int n = lim(a.n(0, 1), 1, 10); for (Player p : ps) { for (int i = 0; i < n; i++) { Location l = lado(p, 2, .5); Entity s = l.getWorld().spawnEntity(l, EntityType.valueOf("spider")), k = l.getWorld().spawnEntity(l, EntityType.valueOf("skeleton")); s.addPassenger(k); if (!by.isEmpty()) { k.setCustomName("§d" + by); k.setCustomNameVisible(true); } } avisa(p, by, "araña con jinete"); } return n + " jinete(s)"; }
            case "efecto": case "effect": { var t = LiveTok.effectType(a.s(0, "speed")); if (t == null) throw new IllegalArgumentException("Efecto desconocido: " + a.s(0, "")); int sg = lim(a.oi("sec", a.n(1, 10)), 1, 3600), n = lim(a.oi("lvl", a.n(2, 1)), 1, 10); for (Player p : ps) { p.addPotionEffect(new PotionEffect(t, sg * 20, n - 1, false, true, true)); avisa(p, by, a.s(0, "")); } return "Efecto " + a.s(0, "speed"); }
            case "quitarefectos": case "cleareffects": for (Player p : ps) for (PotionEffect e : p.getActivePotionEffects()) p.removePotionEffect(e.getType()); return "Efectos quitados";
            case "dar": case "give": { Material t = LiveTok.material(a.s(0, "cooked_beef")); if (t == null) throw new IllegalArgumentException("Objeto desconocido: " + a.s(0, "")); int n = lim(a.n(1, 1), 1, 2304); for (Player p : ps) { for (ItemStack r : p.getInventory().addItem(new ItemStack(t, n)).values()) p.getWorld().dropItem(p.getLocation(), r); avisa(p, by, n + "× " + a.s(0, "")); } return n + "× " + t.name(); }
            case "curar": case "heal": for (Player p : ps) { p.setHealth(p.v().getMaxHealth()); p.setFireTicks(0); avisa(p, by, "curación"); } return "Curado";
            case "comer": case "feed": for (Player p : ps) { p.setFoodLevel(20); p.setSaturation(10); avisa(p, by, "comida"); } return "Alimentado";
            case "rayo": case "lightning": return m.efecto(new Args(new String[] { "rayo", "" + lim(a.n(0, 1), 1, 20) }, 0), by, ps);
            case "lluvia": case "rain": case "capa": case "layer": { Material b = LiveTok.material(a.s(0, "sand")); if (b == null || !b.isBlock()) throw new IllegalArgumentException("Bloque desconocido: " + a.s(0, "")); boolean capa = sub.equals("capa") || sub.equals("layer"); for (Player p : ps) { if (capa) { int r = lim(a.oi("r", 3), 0, 12), h = lim(a.oi("h", 8), 1, 40); for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) { Location l = p.getLocation().add(x, h, z); l.setX(l.getBlockX() + .5); l.setZ(l.getBlockZ() + .5); if (l.getBlock().getType().isAir()) p.getWorld().spawnFallingBlock(l, b.createBlockData()); } } else for (int i = 0, n = lim(a.n(1, 4), 1, 128); i < n; i++) Bukkit.getScheduler().runTaskLater(null, () -> { Location l = lado(p, a.od("r", 2), a.od("h", 10)); l.getWorld().spawnFallingBlock(l, b.createBlockData()); }, i * 2L); avisa(p, by, a.s(0, "")); } return capa ? "Capa creada" : "Lluvia de bloques"; }
            case "control": for (Player p : ps) { for (ItemStack r : p.getInventory().addItem(m.control(p)).values()) p.getWorld().dropItem(p.getLocation(), r); avisa(p, by, "control estelar"); } return "Control estelar: clic derecho lanza el ataque donde miras; agachado, cambia de ataque";
            case "cine": { String q = a.s(0, "").toLowerCase(Locale.ROOT); if (!q.matches("on|off|siempre")) return "Cinemáticas: /lt cine on (con descanso entre una y otra), siempre u off"; LiveTok.YO.cfg.addProperty("cine", q); LiveTok.YO.guarda(); return q.equals("off") ? "Cinemáticas apagadas: los ataques estelares se ven desde tu personaje" : q.equals("siempre") ? "Cinemáticas en todos los ataques estelares" : "Cinemáticas encendidas, con descanso entre una y otra"; }
            case "hora": case "time": { String t = a.s(0, "dia"); long k = t.matches("noche|night") ? 13000 : t.matches("medianoche|midnight") ? 18000 : t.matches("mediodia|noon") ? 6000 : 1000; Bukkit.getWorlds().get(0).setTime(k); return "Hora: " + t; }
            case "clima": case "weather": { String t = a.s(0, "sol"); int sg = lim(a.n(1, 300), 10, 86400); World w = Bukkit.getWorlds().get(0); if (t.matches("sol|clear")) w.setStorm(false); else { w.setStorm(true); if (t.matches("tormenta|thunder")) w.setThundering(true); w.setWeatherDuration(sg * 20); w.setThunderDuration(sg * 20); } return "Clima: " + t; }
            case "lanzar": case "launch": { double f = Math.min(5, a.od("power", 1.6)); for (Player p : ps) { p.setVelocity(p.getVelocity().add(new Vector(R.nextGaussian() * .3, f, R.nextGaussian() * .3))); avisa(p, by, "¡por los aires!"); } return "Lanzado"; }
            case "titulo": case "title": { String[] t = ChatColor.translateAlternateColorCodes('&', a.rest(0)).split("\\|", 2); for (Player p : ps) p.showTitle(io.livetok.mc.text.Title.title(new io.livetok.mc.text.Component(ChatColor.texto(t[0])), new io.livetok.mc.text.Component(ChatColor.texto(t.length > 1 ? t[1] : "")), io.livetok.mc.text.Title.Times.times(java.time.Duration.ofMillis(250), java.time.Duration.ofMillis(2500), java.time.Duration.ofMillis(750)))); return "Título enviado"; }
            case "barra": case "actionbar": for (Player p : ps) p.sendActionBar(new io.livetok.mc.text.Component(ChatColor.texto(ChatColor.translateAlternateColorCodes('&', a.rest(0))))); return "Mensaje enviado";
            case "decir": case "say": Bukkit.broadcastMessage(P + ChatColor.translateAlternateColorCodes('&', a.rest(0))); return null;
            case "chat": { String u = a.s(0, "?").replaceAll("[^\\p{L}\\p{N}_.\\-]", ""), t = ChatColor.stripColor(a.rest(1)).replace('§', ' '); Bukkit.broadcastMessage("§8[§d♪ LIVE§8] §b" + u + "§8: §f" + (t.length() > 200 ? t.substring(0, 200) : t)); return null; }
            case "caosya": { List<String> l = List.of("tnt 3", "rayo 2", "creeper 1", "zombie 3", "meteorito 1", "tornado 8", "terremoto 6", "luna 8", "lento 8", "mareo 6", "lanzar 1", "yunques 4", "misterio 1"); return m.efecto(new Args(l.get(R.nextInt(l.size())).split(" "), 0), by, ps); }
            case "score": { com.google.gson.JsonObject o = com.google.gson.JsonParser.parseString(m.comando(new Args(new String[] { "estado" }, 0), ps)).getAsJsonObject(); return "Victorias " + o.get("victorias") + " · Derrotas " + o.get("derrotas"); }
            case "bloque": case "block": { World w = a.pos.size() > 3 ? Bukkit.getWorld(a.s(3, "")) : Bukkit.getWorlds().get(0); if (w == null) throw new IllegalArgumentException("Mundo desconocido"); return "block " + w.getBlockAt(a.n(0, 0), a.n(1, 0), a.n(2, 0)).getType().name(); }
            case "contar": case "count": { World w = Bukkit.getWorld(a.s(0, "world")); if (w == null) throw new IllegalArgumentException("Mundo desconocido"); Map<String, Integer> c = new TreeMap<>(); for (Entity e : w.getEntities()) c.merge(e.getType().name(), 1, Integer::sum); return "count " + c; }
            default: if (LiveTok.mobType(sub) != null || m.efectos().contains(sub)) { a.pos.add(0, sub); return m.efecto(a, by, ps); } throw new IllegalArgumentException("Orden desconocida: " + sub + " (usa /lt ayuda)");
        }
    }
    static boolean esVerbo(String s) { return s.toLowerCase(Locale.ROOT).matches("iniciar|empezar|inicio|start|parar|terminar|quitar|salir|stop|reiniciar|otra|reset|ganar|win|perder|lose|ir|entrar|tp|build"); }
    /** «/lt bedrockbox 11 9 iniciar»: los números son las medidas del modo, en su orden. */
    private static String juego(String id, Args a, List<Player> ps, io.livetok.modos.Motor m) {
        List<String> nums = new ArrayList<>(); String acc = "start"; for (String s : a.pos) { if (s.matches("\\d+")) nums.add(s); else if (s.matches("\\d+[xX]\\d+")) nums.addAll(List.of(s.split("[xX]"))); else if (esVerbo(s)) acc = s.equals("build") ? "start" : s; else throw new IllegalArgumentException("No entiendo «" + s + "». Ejemplo: /lt " + id + " iniciar"); }
        String[] k = m.medidas(id); for (int i = 0; i < nums.size() && i < k.length; i++) a.opt.putIfAbsent(k[i], nums.get(i)); Args b = new Args(new String[] { id, acc }, 0); b.opt.putAll(a.opt); return m.comando(b, ps);
    }
    /** Crédito obligatorio: ver CREDITOS.md. */
    static final String CREDITO = "Creado por Nightkronz · TikTok @nightkronzz";
    static void ayuda(Player p) {
        if (p == null) return; p.sendMessage(P + "§lLiveTok " + LiveTok.version());
        for (String s : new String[] { "§f/lt bedrockbox 11 9 §7caja de bedrock de 11 de ancho y 9 de alto", "§f/lt tntbox iniciar §7un mundo entero de TNT", "§f/lt supervivencia §7tu mundo de siempre, con el chat en contra", "§f/lt caos §7un desastre al azar cada pocos segundos", "§f/lt lista §7todos los modos · §f/lt <modo> iniciar", "§f/lt parar §7termina y borra todo · §f/lt reiniciar", "§f/lt e <efecto> [cantidad] §7prueba un regalo", "§f/lt control §7el mando de los ataques estelares · §f/lt cine off §7sin cinemáticas", "§f/lt limpiar §7borra restos de arenas antiguas cerca de ti" }) p.sendMessage(" " + s); p.sendMessage(" §d" + CREDITO);
    }
    /** Borra arenas que dejó el plugin antiguo: la que guardó en su configuración y los suelos cuadrados que se quedaron flotando cerca. */
    static String limpiaViejo(Player p, int r) {
        int n = 0; java.nio.file.Path c = java.nio.file.Path.of("plugins/LiveTokBridge/config.yml");
        try { if (java.nio.file.Files.exists(c)) { Map<String, String> k = new HashMap<>(); String s = ""; for (String l : java.nio.file.Files.readAllLines(c)) { if (l.matches("\\w+:\\s*")) s = l.trim().replace(":", ""); else if (l.matches("\\s+\\w+:.*")) { String[] q = l.trim().split(":", 2); k.put(s + "." + q[0], q[1].trim().replaceAll("^['\"]|['\"]$", "")); } } String md = k.getOrDefault("arena.mode", ""); if (!md.isEmpty()) { World w = Bukkit.getWorld(k.getOrDefault("arena.world", "world")); if (w == null) w = Bukkit.getWorlds().get(0); int rr = md.equals("tntbox") ? 5 : md.equals("sandbox") ? 7 : 16, h = md.equals("tntbox") ? 16 : md.equals("sandbox") ? 8 : 4; n += borra(w, Integer.parseInt(k.get("arena.x")), Integer.parseInt(k.get("arena.y")), Integer.parseInt(k.get("arena.z")), rr, h); java.nio.file.Files.move(c, c.resolveSibling("config-limpiado.yml"), java.nio.file.StandardCopyOption.REPLACE_EXISTING); } } } catch (Exception e) { LiveTok.LOG.warn("Limpieza: {}", e.toString()); }
        if (p != null && !Mundos.nuestro(p.getWorld().h)) { World w = p.getWorld(); int px = p.getLocation().getBlockX(), py = p.getLocation().getBlockY(), pz = p.getLocation().getBlockZ();
            Object[][] t = { { "OBSIDIAN", 5, 16, "GLASS" }, { "SMOOTH_STONE", 7, 8, "GLASS" }, { "GRASS_BLOCK", 16, 4, "STONE_BRICKS" } };
            for (int y = Math.max(w.getMinHeight(), py - r); y <= Math.min(w.getMaxHeight() - 1, py + r); y++) for (int x = px - r; x <= px + r; x++) for (int z = pz - r; z <= pz + r; z++) { String b = w.getBlockAt(x, y, z).getType().name(); for (Object[] q : t) { int k = (int) q[1]; if (!b.equals(q[0]) || !es(w, x + k, y, z + k, q[0]) || !es(w, x - k, y, z - k, q[0]) || !es(w, x + k, y, z - k, q[0]) || !es(w, x - k, y, z + k, q[0]) || es(w, x + k + 1, y, z, q[0]) || es(w, x - k - 1, y, z, q[0])) continue; boolean todo = true; for (int i = -k; i <= k && todo; i++) for (int j = -k; j <= k && todo; j++) if (!es(w, x + i, y, z + j, q[0])) todo = false; if (!todo || q[0].equals("GRASS_BLOCK") && !es(w, x + k, y + 1, z, q[3]) && !w.getBlockAt(x, y - 1, z).getType().isAir()) continue; n += borra(w, x, y + 1, z, k, (int) q[2]); } } }
        return n == 0 ? "No encontré restos de arenas cerca" : "Restos borrados: " + n + " bloques";
    }
    private static boolean es(World w, int x, int y, int z, Object n) { return w.getBlockAt(x, y, z).getType().name().equals(n); }
    private static int borra(World w, int ox, int oy, int oz, int r, int h) { int n = 0; for (int x = -r; x <= r; x++) for (int z = -r; z <= r; z++) for (int y = -1; y <= h + 2; y++) { Block b = w.getBlockAt(ox + x, oy + y, oz + z); if (!b.getType().isAir()) { b.setBlockData(Material.AIR.createBlockData(), false); n++; } } return n; }
}
