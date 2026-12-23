package io.livetok.mod.client.mixin;
import io.livetok.mod.client.Cine;
import net.minecraft.client.CameraType;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;
/** En una cinemática la vista cuenta como tercera persona: se ve al personaje y no la mano. */
@Mixin(CameraType.class)
abstract class MVista {
    @Inject(method = "isFirstPerson", at = @At("HEAD"), cancellable = true) private void livetok$cine(CallbackInfoReturnable<Boolean> ci) { if (Cine.fuera()) ci.setReturnValue(false); }
}
