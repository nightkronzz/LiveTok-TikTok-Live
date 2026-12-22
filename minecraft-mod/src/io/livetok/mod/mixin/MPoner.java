package io.livetok.mod.mixin;
import io.livetok.mod.*;
import net.minecraft.core.BlockPos;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.item.*;
import net.minecraft.world.item.context.BlockPlaceContext;
import net.minecraft.world.level.block.state.BlockState;
import org.spongepowered.asm.mixin.*;
import org.spongepowered.asm.mixin.injection.*;
import org.spongepowered.asm.mixin.injection.callback.*;
@Mixin(BlockItem.class)
abstract class MPoner {
    @Unique private static BlockState livetok$antes; @Unique private static BlockPos livetok$donde; @Unique private static ItemStack livetok$pila;
    @Inject(method = "place", at = @At("HEAD")) private void livetok$antes(BlockPlaceContext x, CallbackInfoReturnable<InteractionResult> c) { if (!(x.getPlayer() instanceof ServerPlayer)) return; livetok$donde = x.getClickedPos().immutable(); livetok$antes = x.getLevel().getBlockState(livetok$donde); livetok$pila = x.getItemInHand().copy(); }
    @Inject(method = "place", at = @At("RETURN"), cancellable = true) private void livetok$pone(BlockPlaceContext x, CallbackInfoReturnable<InteractionResult> c) {
        if (!(x.getPlayer() instanceof ServerPlayer p) || !c.getReturnValue().consumesAction() || livetok$donde == null || !livetok$donde.equals(x.getClickedPos())) return;
        BlockPos q = livetok$donde; BlockState a = livetok$antes; if (Ganchos.pone(p, q)) return;
        x.getLevel().setBlock(q, a, 2 | 16 | 32); p.setItemInHand(x.getHand(), livetok$pila); p.inventoryMenu.sendAllDataToRemote(); c.setReturnValue(InteractionResult.FAIL);
    }
}
