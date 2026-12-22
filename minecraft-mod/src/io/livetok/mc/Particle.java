package io.livetok.mc;
import java.util.*;
import io.livetok.mc.block.data.BlockData;
import net.minecraft.core.particles.*;
import net.minecraft.core.registries.BuiltInRegistries;
public final class Particle {
    private static final Map<String, Particle> T = new HashMap<>(); private final ParticleType<?> t; private final String n;
    private Particle(String n, ParticleType<?> t) { this.n = n; this.t = t; }
    public static Particle valueOf(String s) { String k = s.toLowerCase(Locale.ROOT); Particle p = T.get(k); if (p != null) return p; var id = net.minecraft.resources.Identifier.tryParse(k); var o = id == null ? null : BuiltInRegistries.PARTICLE_TYPE.getValue(id); if (o == null) throw new IllegalArgumentException(s); T.put(k, p = new Particle(k, o)); return p; }
    public static final Particle CLOUD = valueOf("cloud");
    public static final class DustOptions { final int c; final float s; public DustOptions(Color c, float s) { this.c = c.asRGB(); this.s = Math.max(.01f, Math.min(4, s)); } }
    @SuppressWarnings("unchecked") ParticleOptions con(Object d) {
        if (t instanceof SimpleParticleType s) return s;
        if (d instanceof DustOptions o) return new DustParticleOptions(o.c, o.s);
        if (d instanceof BlockData b) return new BlockParticleOption((ParticleType<BlockParticleOption>) t, b.s);
        if (t == ParticleTypes.FLASH || t == ParticleTypes.ENTITY_EFFECT) return ColorParticleOption.create((ParticleType<ColorParticleOption>) t, d instanceof Color c ? c.argb : 0xffffffff);
        if (n.equals("dragon_breath")) return PowerParticleOption.create((ParticleType<PowerParticleOption>) t, 1f);
        return null;
    }
}
