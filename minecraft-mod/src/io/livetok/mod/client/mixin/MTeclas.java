package io.livetok.mod.client.mixin;
import io.livetok.mod.client.Cine;
import net.minecraft.client.player.*;
import net.minecraft.world.entity.player.Input;
import net.minecraft.world.phys.Vec2;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
/** Durante una cinemática el personaje no anda a ciegas. */
@Mixin(KeyboardInput.class)
abstract class MTeclas extends ClientInput {
    @Inject(method = "tick", at = @At("TAIL")) private void livetok$cine(CallbackInfo ci) { if (Cine.quieto()) { keyPresses = Input.EMPTY; moveVector = Vec2.ZERO; } }
}
