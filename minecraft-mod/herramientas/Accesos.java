import java.nio.file.*;
import java.util.*;
import java.util.zip.*;
import org.objectweb.asm.*;

/** Convierte la lista corta «m Clase método,método» / «f Clase campo» / «c Clase» en un accesswidener completo: Accesos <corta> <juego.jar> <salida>. */
public class Accesos {
    public static void main(String[] a) throws Exception {
        StringBuilder o = new StringBuilder("accessWidener v2 official\n"); boolean[] mal = { false };
        try (ZipFile z = new ZipFile(a[1])) {
            Map<String, List<String>> ix = new HashMap<>(); var en = z.entries(); while (en.hasMoreElements()) { String n = en.nextElement().getName(); if (n.endsWith(".class")) { n = n.substring(0, n.length() - 6); ix.computeIfAbsent(n.substring(n.lastIndexOf('/') + 1), k -> new ArrayList<>()).add(n); } }
            for (String s : Files.readAllLines(Path.of(a[0]))) {
                s = s.replaceAll("#.*", "").trim(); if (s.isEmpty()) continue; String[] k = s.split("\\s+"); List<String> cs = k[1].contains("/") ? List.of(k[1]) : ix.getOrDefault(k[1], List.of());
                if (cs.size() != 1) { System.err.println("No existe en el juego: " + k[1] + " " + cs); mal[0] = true; continue; } String c = cs.get(0);
                if (k[0].equals("c")) { o.append("accessible\tclass\t").append(c).append('\n'); continue; } if (k[0].equals("x")) { o.append("extendable\tclass\t").append(c).append('\n'); continue; }
                Set<String> q = new LinkedHashSet<>(List.of(k[2].split(","))), v = new HashSet<>(); boolean me = k[0].equals("m");
                new ClassReader(z.getInputStream(z.getEntry(c + ".class")).readAllBytes()).accept(new ClassVisitor(Opcodes.ASM9) {
                    @Override public MethodVisitor visitMethod(int ac, String n, String d, String g, String[] e) { if (me && q.contains(n) && (ac & (Opcodes.ACC_BRIDGE | Opcodes.ACC_SYNTHETIC)) == 0) { v.add(n); o.append("accessible\tmethod\t" + c + "\t" + n + "\t" + d + "\n"); } return null; }
                    @Override public FieldVisitor visitField(int ac, String n, String d, String g, Object x) { if (!me && q.contains(n)) { v.add(n); o.append("accessible\tfield\t" + c + "\t" + n + "\t" + d + "\n"); if ((ac & Opcodes.ACC_FINAL) != 0 && (ac & Opcodes.ACC_STATIC) == 0) o.append("mutable\tfield\t" + c + "\t" + n + "\t" + d + "\n"); } return null; }
                }, ClassReader.SKIP_CODE);
                for (String x : q) if (!v.contains(x)) { System.err.println("No existe en el juego: " + c + " " + x); mal[0] = true; }
            }
        }
        Files.writeString(Path.of(a[2]), o); if (mal[0]) System.exit(1);
    }
}
