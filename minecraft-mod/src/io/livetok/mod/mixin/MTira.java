package io.livetok.mod.mixin;
import io.livetok.mod.Ganchos;
import net.minecraft.server.level.ServerPlayer;
import org.spongepowered.asm.mixin.*;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.*;
@Mixin(ServerPlayer.class)
abstract class MTira { @Inject(method = "drop(Z)V", at = @At("HEAD"), cancellable = true) private void livetok$tira(boolean t, CallbackInfo c) { ServerPlayer p = (ServerPlayer) (Object) this; if (Ganchos.sinTirar(p)) { p.inventoryMenu.sendAllDataToRemote(); c.cancel(); } } }
