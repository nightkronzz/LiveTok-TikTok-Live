package io.livetok.mod;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import com.google.gson.*;
import io.livetok.mc.Bukkit;
import io.livetok.modos.Motor;
import net.fabricmc.api.ModInitializer;
import net.fabricmc.fabric.api.command.v2.CommandRegistrationCallback;
import net.fabricmc.fabric.api.event.lifecycle.v1.*;
import net.fabricmc.loader.api.FabricLoader;
import org.slf4j.*;
/** Entrada del mod: vale para el servidor y para el juego. */
public final class LiveTok implements ModInitializer {
    public static final Logger LOG = LoggerFactory.getLogger("LiveTok");
    public static LiveTok YO; public static Motor motor;
    public static String version() { return FabricLoader.getInstance().getModContainer("livetok").map(m -> m.getMetadata().getVersion().getFriendlyString()).orElse("?"); }
    public JsonObject cfg = new JsonObject(); private boolean vivo;
    @Override public void onInitialize() {
        YO = this; if (Boolean.getBoolean("livetok.audita")) org.spongepowered.asm.mixin.MixinEnvironment.getCurrentEnvironment().audit(); Mundos.registra(); Red.registra(); Ganchos.registra();
        CommandRegistrationCallback.EVENT.register((d, r, e) -> Comandos.registra(d));
        ServerLifecycleEvents.SERVER_STARTING.register(s -> { Bukkit.empieza(s); Mundos.barre(s); carga(); });
        ServerLifecycleEvents.SERVER_STARTED.register(s -> { vivo = true; Mundos.prepara(s); io.livetok.mc.event.Event.limpia(); motor = new Motor(this); String viejo = Comandos.limpiaViejo(null, 0); if (viejo.startsWith("Restos")) LOG.info("[LiveTok] Arena del plugin antiguo quitada. {}", viejo); LOG.info("[LiveTok] LISTO {} · {} modos · Minecraft {}", version(), motor.ids().size(), s.getServerVersion()); });
        ServerLifecycleEvents.SERVER_STOPPING.register(s -> { if (motor != null) try { motor.apagar(); } catch (Throwable e) { LOG.warn("Al apagar", e); } vivo = false; motor = null; });
        ServerTickEvents.END_SERVER_TICK.register(s -> { if (s.getTickCount() % 20 == 0) Red.permisos(); Bukkit.getScheduler().late(); for (var p : Bukkit.getOnlinePlayers()) p.late(); });
    }
    /** Criatura por su nombre, sin contar lo que no es una criatura. */
    public static io.livetok.mc.entity.EntityType mobType(String t) { try { var e = io.livetok.mc.entity.EntityType.valueOf(t.toLowerCase(java.util.Locale.ROOT).replace("minecraft:", "")); return e.isAlive() ? e : null; } catch (IllegalArgumentException e) { return null; } }
    public static io.livetok.mc.potion.PotionEffectType effectType(String n) { return io.livetok.mc.potion.PotionEffectType.getByName(n.toLowerCase(java.util.Locale.ROOT).replace("minecraft:", "")); }
    public static io.livetok.mc.Material material(String n) { return io.livetok.mc.Material.matchMaterial(n); }
    public boolean isEnabled() { return vivo; }
    public File getDataFolder() { return FabricLoader.getInstance().getConfigDir().resolve("livetok").toFile(); }
    public InputStream getResource(String n) { return LiveTok.class.getResourceAsStream("/" + n); }
    private Path fcfg() { return getDataFolder().toPath().resolve("ajustes.json"); }
    private void carga() { try { if (Files.exists(fcfg())) cfg = JsonParser.parseString(Files.readString(fcfg())).getAsJsonObject(); } catch (Exception e) { LOG.warn("Ajustes: {}", e.toString()); } }
    public void guarda() { try { getDataFolder().mkdirs(); Files.writeString(fcfg(), cfg.toString(), StandardCharsets.UTF_8); } catch (Exception e) { LOG.warn("Ajustes: {}", e.toString()); } }
    public String objetivo() { return cfg.has("objetivo") ? cfg.get("objetivo").getAsString() : "@a"; }
    /** Registro con los nombres que usan los modos. */
    public static final class Registro { public void info(String s) { LOG.info(s); } public void warning(String s) { LOG.warn(s); } public void aviso(String s, Throwable e) { LOG.warn(s, e); } }
    private static final Registro REG = new Registro(); public Registro getLogger() { return REG; }
}
