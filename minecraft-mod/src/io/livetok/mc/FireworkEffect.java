package io.livetok.mc;
import net.minecraft.world.item.component.FireworkExplosion;
public final class FireworkEffect { public final FireworkExplosion e; FireworkEffect(FireworkExplosion e) { this.e = e; }
    public enum Type { BALL(FireworkExplosion.Shape.SMALL_BALL), BALL_LARGE(FireworkExplosion.Shape.LARGE_BALL), STAR(FireworkExplosion.Shape.STAR), BURST(FireworkExplosion.Shape.BURST), CREEPER(FireworkExplosion.Shape.CREEPER); final FireworkExplosion.Shape s; Type(FireworkExplosion.Shape s) { this.s = s; } }
    public static Builder builder() { return new Builder(); }
    public static final class Builder { private Type t = Type.BALL; private boolean f, r; private final it.unimi.dsi.fastutil.ints.IntArrayList a = new it.unimi.dsi.fastutil.ints.IntArrayList(), b = new it.unimi.dsi.fastutil.ints.IntArrayList();
        public Builder with(Type x) { t = x; return this; } public Builder withColor(Color... c) { for (Color q : c) a.add(q.asRGB()); return this; } public Builder withFade(Color... c) { for (Color q : c) b.add(q.asRGB()); return this; } public Builder flicker(boolean x) { f = x; return this; } public Builder trail(boolean x) { r = x; return this; }
        public FireworkEffect build() { return new FireworkEffect(new FireworkExplosion(t.s, a, b, r, f)); } } }
