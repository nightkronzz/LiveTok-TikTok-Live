package io.livetok.mc.event;
import java.lang.annotation.*;
@Retention(RetentionPolicy.RUNTIME) @Target(ElementType.METHOD) public @interface EventHandler { EventPriority priority() default EventPriority.NORMAL; }
