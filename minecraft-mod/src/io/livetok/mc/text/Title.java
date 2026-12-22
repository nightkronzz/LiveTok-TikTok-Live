package io.livetok.mc.text;
import java.time.Duration;
public final class Title { public final Component a, b; public final Times t; private Title(Component a, Component b, Times t) { this.a = a; this.b = b; this.t = t; } public static Title title(Component a, Component b, Times t) { return new Title(a, b, t); }
    public static final class Times { public final int i, s, o; private Times(int i, int s, int o) { this.i = i; this.s = s; this.o = o; } public static Times times(Duration a, Duration b, Duration c) { return new Times((int) (a.toMillis() / 50), (int) (b.toMillis() / 50), (int) (c.toMillis() / 50)); } } }
