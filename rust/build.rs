use std::path::Path;

fn main() {
    // Mensajes de TikTok LIVE (protobuf) → código Rust, sin necesitar protoc instalado.
    let fds = protox::compile(["proto/webcast.proto"], ["proto"]).expect("webcast.proto");
    prost_build::Config::new().compile_fds(fds).expect("prost");
    println!("cargo:rerun-if-changed=proto/webcast.proto");

    // El mod de Minecraft va dentro del ejecutable.
    let carpeta = Path::new(env!("CARGO_MANIFEST_DIR")).join("../minecraft-mod");
    let ficha = std::fs::read_to_string(carpeta.join("resources/fabric.mod.json")).expect("fabric.mod.json");
    let version = serde_json::from_str::<serde_json::Value>(&ficha).expect("fabric.mod.json")["version"].as_str().expect("versión del mod").to_string();
    let jar = carpeta.join(format!("dist/livetok-mc-{version}.jar"));
    if !jar.exists() {
        panic!("\n\nFalta minecraft-mod/dist/livetok-mc-{version}.jar. Créalo con «node minecraft-mod/construir.mjs» o descárgalo de las Releases de GitHub.\n\n");
    }
    println!("cargo:rustc-env=LIVETOK_MOD_VERSION={version}");
    println!("cargo:rustc-env=LIVETOK_MOD_JAR={}", jar.display());

    // Un archivo nuevo en estas carpetas también tiene que entrar en el ejecutable.
    for ruta in ["public", "presets", "recursos", "minecraft-mod/dist", "minecraft-mod/servidor.json", "minecraft-mod/resources/fabric.mod.json"] {
        println!("cargo:rerun-if-changed=../{ruta}");
    }
    tauri_build::build()
}
