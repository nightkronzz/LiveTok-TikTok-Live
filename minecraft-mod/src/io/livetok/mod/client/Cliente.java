package io.livetok.mod.client;
import java.nio.charset.StandardCharsets;
import com.google.gson.*;
import io.livetok.mod.*;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.networking.v1.*;
import net.fabricmc.fabric.api.client.rendering.v1.hud.*;
import net.fabricmc.fabric.api.client.rendering.v1.level.LevelRenderEvents;
/** Entrada del mod en el juego del jugador: recibe lo que manda el servidor y lo dibuja. */
public final class Cliente implements ClientModInitializer {
    /** Reloj propio en ticks: se para con la pausa. */
    static int tick; static float parcial;
    static double ahora() { return tick + parcial; }
    @Override public void onInitializeClient() {
        ClientPlayConnectionEvents.JOIN.register((h, s, c) -> { limpia(); if (ClientPlayNetworking.canSend(Red.Hola.TIPO)) s.sendPacket(new Red.Hola(Red.PROTOCOLO, LiveTok.version())); });
        ClientPlayConnectionEvents.DISCONNECT.register((h, c) -> { limpia(); Enlace.sale(); }); Enlace.registra();
        ClientPlayNetworking.registerGlobalReceiver(Red.Dato.TIPO, (d, c) -> { try { recibe(d.t(), d.b()); } catch (Exception e) { LiveTok.LOG.warn("[LiveTok] Mensaje {}: {}", d.t(), e.toString()); } });
        ClientTickEvents.END_CLIENT_TICK.register(mc -> { Enlace.tick(mc); if (!mc.isPaused()) { tick++; Escena.tick(mc); Cine.tick(mc); Pantalla.tick(); } });
        LevelRenderEvents.COLLECT_SUBMITS.register(Escena::pinta);
        HudElementRegistry.attachElementBefore(VanillaHudElements.CHAT, Mundos.id("pantalla"), Pantalla::pinta); Cine.registra();
    }
    static void limpia() { Escena.limpia(); Pantalla.limpia(); Cine.fin(); }
    private static void recibe(String t, byte[] b) throws java.io.IOException {
        if (t.length() == 2 && t.charAt(0) == 'm') { Escena.modelo(t.charAt(1), new java.io.DataInputStream(new java.io.ByteArrayInputStream(b))); return; }
        JsonObject o = JsonParser.parseString(new String(b, StandardCharsets.UTF_8)).getAsJsonObject();
        switch (t) { case "marca", "onda", "bola", "haz", "sacude", "esfera", "brillo", "aspira", "nebula", "trazos" -> Escena.efecto(t, o); case "cine" -> Cine.recibe(o); case "fin" -> { Pantalla.limpia(); Escena.fin(); Cine.fin(); } case "puede", "resp", "ronda" -> Enlace.recibe(t, o); default -> Pantalla.recibe(t, o); }
    }
    static double n(JsonObject o, String k, double d) { return o.has(k) ? o.get(k).getAsDouble() : d; }
    static String s(JsonObject o, String k) { return o.has(k) ? o.get(k).getAsString() : ""; }
    static int color(String s) { try { return Integer.parseInt(s.replace("#", ""), 16) & 0xffffff; } catch (NumberFormatException e) { return 0xffffff; } }
}
