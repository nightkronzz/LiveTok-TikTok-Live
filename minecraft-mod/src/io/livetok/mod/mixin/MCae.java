package io.livetok.mod.mixin;
import io.livetok.mod.Ganchos;
import net.minecraft.core.BlockPos;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.entity.item.FallingBlockEntity;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.state.BlockState;
import org.spongepowered.asm.mixin.*;
import org.spongepowered.asm.mixin.injection.*;
@Mixin(FallingBlockEntity.class)
abstract class MCae {
    @Redirect(method = "tick", at = @At(value = "INVOKE", target = "Lnet/minecraft/world/level/Level;setBlockAndUpdate(Lnet/minecraft/core/BlockPos;Lnet/minecraft/world/level/block/state/BlockState;)Z")) private boolean livetok$posa(Level l, BlockPos p, BlockState s) {
        if (l instanceof ServerLevel && !Ganchos.aterriza((FallingBlockEntity) (Object) this, p)) return true; return l.setBlockAndUpdate(p, s);
    }
}
