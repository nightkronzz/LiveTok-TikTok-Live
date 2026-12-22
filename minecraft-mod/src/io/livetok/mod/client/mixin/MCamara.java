package io.livetok.mod.client.mixin;
import io.livetok.mod.client.Escena;
import net.minecraft.client.Camera;
import org.spongepowered.asm.mixin.*;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
/** La cámara tiembla con las explosiones y los pasos de los gigantes. */
@Mixin(Camera.class)
abstract class MCamara {
    @Shadow private float xRot; @Shadow private float yRot; @Shadow protected abstract void setRotation(float yaw, float pitch); @Shadow protected abstract void move(float a, float b, float c);
    @Inject(method = "alignWithEntity", at = @At("TAIL")) private void livetok$sacude(float parcial, CallbackInfo ci) { float[] s = Escena.sacudida(parcial); if (s == null) return; setRotation(yRot + s[0], xRot + s[1]); move(0, s[2], s[3]); }
}
