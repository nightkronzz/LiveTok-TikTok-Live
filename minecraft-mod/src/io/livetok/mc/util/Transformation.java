package io.livetok.mc.util;
import org.joml.*;
public final class Transformation { public final com.mojang.math.Transformation t;
    public Transformation(Vector3f a, AxisAngle4f b, Vector3f c, AxisAngle4f d) { t = new com.mojang.math.Transformation(a, new Quaternionf(b), c, new Quaternionf(d)); } }
