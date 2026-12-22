package io.livetok.mod.mixin;
import io.livetok.mod.Ganchos;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.inventory.*;
import org.spongepowered.asm.mixin.*;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.*;
@Mixin(AbstractContainerMenu.class)
abstract class MMenu { @Inject(method = "clicked", at = @At("HEAD"), cancellable = true) private void livetok$clic(int h, int b, ContainerInput i, Player p, CallbackInfo c) { AbstractContainerMenu m = (AbstractContainerMenu) (Object) this; if (p instanceof ServerPlayer && Ganchos.sinTirar(p) && (h == -999 || i == ContainerInput.THROW || m instanceof InventoryMenu && h >= 5 && h <= 8)) { m.sendAllDataToRemote(); c.cancel(); } } }
