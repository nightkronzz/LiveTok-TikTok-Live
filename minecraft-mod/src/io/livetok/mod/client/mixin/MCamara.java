package io.livetok.mod.client.mixin;
import io.livetok.mod.client.*;
import net.minecraft.client.Camera;
import org.spongepowered.asm.mixin.*;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.*;
/** La cámara tiembla con las explosiones y los pasos de los gigantes, y sigue el recorrido de las cinemáticas. */
@Mixin(Camera.class)
abstract class MCamara {
    @Shadow private float xRot; @Shadow private float yRot; @Shadow protected abstract void setRotation(float yaw, float pitch); @Shadow protected abstract void move(float a, float b, float c); @Shadow protected abstract void setPosition(double x, double y, double z); @Shadow private net.minecraft.world.entity.Entity entity;
    @Inject(method = "calculateFov", at = @At("RETURN"), cancellable = true) private void livetok$vision(float parcial, CallbackInfoReturnable<Float> ci) { float f = Cine.vision(); if (f != 1) ci.setReturnValue(ci.getReturnValueF() * f); }
    @Inject(method = "alignWithEntity", at = @At("TAIL")) private void livetok$sacude(float parcial, CallbackInfo ci) { double[] c = Cine.camara(entity, parcial); if (c != null) { setPosition(c[0], c[1], c[2]); setRotation((float) c[3], (float) c[4]); } float[] s = Escena.sacudida(parcial); if (s == null) return; setRotation(yRot + s[0], xRot + s[1]); move(0, s[2], s[3]); }
}
