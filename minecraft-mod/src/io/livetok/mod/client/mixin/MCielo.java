package io.livetok.mod.client.mixin;
import io.livetok.mod.client.Cine;
import net.minecraft.client.*;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;
/** En el espacio no hay nubes. */
@Mixin(Options.class)
abstract class MCielo {
    @Inject(method = "getCloudStatus", at = @At("HEAD"), cancellable = true) private void livetok$cine(CallbackInfoReturnable<CloudStatus> ci) { if (Cine.fuerza() > .3) ci.setReturnValue(CloudStatus.OFF); }
}
