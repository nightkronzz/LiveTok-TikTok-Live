package io.livetok.mod.client.mixin;
import io.livetok.mod.client.Escena;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.core.particles.ParticleOptions;
import org.spongepowered.asm.mixin.*;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
/** Cambia las nubes de explosión del juego por las nuestras. */
@Mixin(ClientLevel.class)
abstract class MNubes { @Inject(method = "doAddParticle", at = @At("HEAD"), cancellable = true) private void livetok$nube(ParticleOptions q, boolean a, boolean b, double x, double y, double z, double u, double v, double w, CallbackInfo c) { if (Escena.tapa(q, x, y, z)) c.cancel(); } }
