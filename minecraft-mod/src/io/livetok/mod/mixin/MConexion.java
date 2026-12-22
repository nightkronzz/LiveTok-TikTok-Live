package io.livetok.mod.mixin;
import io.livetok.mod.*;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.server.network.ServerGamePacketListenerImpl;
import org.spongepowered.asm.mixin.*;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.*;
/** Los efectos levantan al jugador muchas veces: el servidor no debe echarlo por «volar». */
@Mixin(ServerGamePacketListenerImpl.class)
abstract class MConexion { @Shadow public ServerPlayer player; @Shadow private int aboveGroundTickCount; @Shadow private int aboveGroundVehicleTickCount; @Inject(method = "tick", at = @At("HEAD")) private void livetok$vuela(CallbackInfo c) { if (LiveTok.motor != null && LiveTok.motor.juega(player.getUUID())) { aboveGroundTickCount = 0; aboveGroundVehicleTickCount = 0; } } }
