package io.livetok.mod.mixin;
import io.livetok.mod.Mundos;
import net.minecraft.server.level.*;
import net.minecraft.world.level.chunk.ChunkAccess;
import org.spongepowered.asm.mixin.*;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.*;
/** Los mundos de los modos no se escriben en el disco: al descargarse vuelven a estar como nuevos. */
@Mixin(ChunkMap.class)
abstract class MTrozos { @Shadow @Final ServerLevel level; @Inject(method = "save", at = @At("HEAD"), cancellable = true) private void livetok$guarda(ChunkAccess c, CallbackInfoReturnable<Boolean> r) { if (Mundos.nuestro(level)) { c.tryMarkSaved(); r.setReturnValue(false); } } }
