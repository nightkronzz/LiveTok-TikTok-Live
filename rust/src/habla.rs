//! Prepara los textos para leerlos en voz alta: letras decoradas, emojis, enlaces y nombres que una voz no sabe decir.
//! Sin esto, a quien se llama «𝓐𝓷𝓪» o solo manda «😂😂» no se le oía nada.
use icu_normalizer::ComposingNormalizer;
use once_cell::sync::Lazy;
use regex::Regex;

/// Letras que solo son adorno y que Unicode no iguala a las normales (ᴀ, 🅐, 🅰).
fn letra(c: char) -> char {
    const PEQUES: [(&str, &str); 1] = [("ᴀʙᴄᴅᴇꜰɢʜɪᴊᴋʟᴍɴᴏᴘǫʀꜱᴛᴜᴠᴡʏᴢ", "abcdefghijklmnopqrstuvwyz")];
    match c as u32 {
        n @ 0x1F150..=0x1F169 => (b'A' + (n - 0x1F150) as u8) as char,
        n @ 0x1F170..=0x1F189 => (b'A' + (n - 0x1F170) as u8) as char,
        0x1D00..=0x1D22 | 0x0262 | 0x026A | 0x0274 | 0x0280 | 0x028F | 0x0299 | 0x029C | 0x029F | 0x01EB | 0xA730 | 0xA731 =>
            PEQUES[0].0.chars().position(|x| x == c).and_then(|i| PEQUES[0].1.chars().nth(i)).unwrap_or(c),
        _ => c,
    }
}
/// Espacios de ancho cero, marcas de dirección, variantes… y lo que el lector de Windows no admite.
pub fn invisible(c: char) -> bool {
    matches!(c as u32, 0..=8 | 0xB | 0xC | 0xE..=0x1F | 0x7F..=0x9F | 0xAD | 0x115F | 0x1160 | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x206F
        | 0x3164 | 0xE000..=0xF8FF | 0xFE00..=0xFE0F | 0xFEFF | 0xFFA0 | 0xFFF0..=0xFFFF | 0xE0000..=0x10FFFF)
}
fn emoji(c: char) -> bool {
    matches!(c as u32, 0x203C | 0x2049 | 0x2190..=0x21FF | 0x2300..=0x23FF | 0x25A0..=0x27BF | 0x2900..=0x297F | 0x2B00..=0x2BFF | 0x3030 | 0x303D | 0x3297 | 0x3299 | 0x1F000..=0x1FBFF)
}
/// Escribe con letras normales lo que venga decorado y quita lo que no se ve.
pub fn llano(s: &str) -> String {
    let (kc, nfc) = (ComposingNormalizer::new_nfkc(), ComposingNormalizer::new_nfc());
    let mut out = String::with_capacity(s.len());
    for c in s.chars().filter(|c| !invisible(*c)).map(letra) {
        // Lo normal (tildes, ñ, 1º) se queda igual; solo se traducen los alfabetos decorados.
        if (c as u32) < 0x250 || emoji(c) { out.push(c); } else { out.push_str(&kc.normalize(c.encode_utf8(&mut [0; 4]))); }
    }
    nfc.normalize(&out).chars().filter(|c| !matches!(*c as u32, 0x300..=0x36F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F)).collect()
}
fn junta(s: &str) -> String { s.split_whitespace().collect::<Vec<_>>().join(" ") }
fn latina(c: char) -> bool { c.is_alphabetic() && (c as u32) < 0x250 }

/// Nombre que se puede decir. Si el apodo son solo símbolos u otro alfabeto, se usa el @usuario.
pub fn nombre(nick: &str, id: &str) -> String {
    let limpia = |s: &str| junta(&llano(s).chars().map(|c| if c.is_alphanumeric() || " .'-".contains(c) { c } else { ' ' }).collect::<String>()).trim_matches(['.', '-', '\'', ' ']).to_string();
    let n = limpia(nick);
    if n.chars().any(latina) { return crate::util::cut(&n, 40); }
    let id = id.rsplit(':').next().unwrap_or("").replace(['_', '.'], " ");
    let u = limpia(id.trim_end_matches(|c: char| c.is_ascii_digit()));
    // «user8273645123» es la cuenta sin nombre que pone TikTok.
    if u.chars().any(latina) && !u.eq_ignore_ascii_case("user") { return crate::util::cut(&u, 40); }
    if n.chars().any(char::is_alphanumeric) { crate::util::cut(&n, 40) } else { "alguien".into() }
}

const EMOJIS: [(&str, &str); 38] = [
    ("😂🤣😹😆😅", "risas"), ("❤♥💖💗💕💞💓💘💝🧡💛💚💙💜🖤🤍🤎🩷🩵🩶❣🫶", "corazón"), ("😍🥰😻🤩", "ojos de amor"), ("😘😚😗😙💋", "beso"),
    ("👏", "aplausos"), ("🔥", "fuego"), ("😭😢😿🥺", "llorando"), ("🙏", "manos juntas"), ("👍", "pulgar arriba"), ("👎", "pulgar abajo"),
    ("😮😱😲🤯😯😳", "asombro"), ("😡😠🤬😤", "enojo"), ("🎉🥳🎊", "fiesta"), ("💀☠", "calavera"), ("👋", "saludos"), ("🤔🧐", "pensando"),
    ("😎", "genial"), ("😴💤🥱", "sueño"), ("🌹🌷🌺🌸💐🌻🥀🌼", "flor"), ("⭐🌟✨💫", "estrella"), ("💪", "fuerza"), ("👀", "ojos"), ("🤡", "payaso"),
    ("💩", "caca"), ("🤮🤢", "asco"), ("😊🙂😀😃😄😁☺😇", "sonrisa"), ("😜😝😛🤪😋", "lengua fuera"), ("😉", "guiño"), ("🙄😒", "ojos en blanco"),
    ("👑", "corona"), ("🎮🕹", "juegos"), ("🎵🎶", "música"), ("💯", "cien"), ("🐐", "cabra"), ("🤝", "trato hecho"), ("😈👿", "diablillo"), ("👻", "fantasma"), ("🎁", "regalo"),
];

/// Comentario listo para leer, o por qué no hay nada que leer. Con texto, los emojis se callan; si el mensaje son solo emojis, se nombran.
pub fn frase(s: &str, emojis: bool) -> Result<String, &'static str> {
    static ENLACE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)\b(?:https?://|www\.)\S+").unwrap());
    static PEGATINA: Lazy<Regex> = Lazy::new(|| Regex::new(r"\[[A-Za-z]{3,24}\]").unwrap()); // emojis propios de TikTok: [laughcry]
    let t = llano(s);
    let t = ENLACE.replace_all(&t, " un enlace ");
    let mut hay = PEGATINA.is_match(&t);
    let t = PEGATINA.replace_all(&t, " ");
    let mut dichos: Vec<&str> = vec![];
    let texto: String = t.chars().map(|c| if emoji(c) {
        hay = true;
        if let Some((_, n)) = EMOJIS.iter().find(|(l, _)| l.contains(c)) { if !dichos.contains(n) { dichos.push(n); } }
        ' '
    } else { c }).collect();
    let texto = junta(&texto);
    if texto.chars().any(char::is_alphanumeric) { return Ok(texto); }
    if hay { return if !emojis { Err("solo trae emojis") } else if dichos.is_empty() { Ok("un emoji".into()) } else { dichos.truncate(3); Ok(dichos.join(", ")) }; }
    if texto.contains(['?', '¿']) { return Ok("pregunta".into()); }
    Err("solo trae signos")
}

/// Palabras que la voz dice mal, cambiadas por cómo suenan. Solo la palabra entera, sin mirar mayúsculas ni tildes.
pub fn pronuncia(texto: &str, lista: &[serde_json::Value]) -> String {
    use crate::util::{js, locale_key, truthy};
    let mut t: Vec<char> = texto.chars().collect();
    for p in lista.iter().take(300) {
        if !truthy(&p["de"]) || !truthy(&p["como"]) { continue; }
        let de: Vec<char> = locale_key(js(&p["de"]).trim().trim_start_matches('@')).chars().collect();
        let como: Vec<char> = js(&p["como"]).trim().chars().take(80).collect();
        if de.is_empty() || como.is_empty() { continue; }
        // locale_key cambia letra por letra: las posiciones coinciden.
        let k: Vec<char> = locale_key(&t.iter().collect::<String>()).chars().collect();
        if k.len() != t.len() { return texto.to_string(); }
        let (mut out, mut i) = (Vec::with_capacity(t.len()), 0);
        while i < t.len() {
            let fin = i + de.len();
            if k[i..].starts_with(&de) && (i == 0 || !k[i - 1].is_alphanumeric()) && k.get(fin).map_or(true, |c| !c.is_alphanumeric()) { out.extend(&como); i = fin; } else { out.push(t[i]); i += 1; }
        }
        t = out;
    }
    t.into_iter().collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn las_letras_decoradas_se_leen() {
        assert_eq!(llano("𝓐𝓷𝓪 𝕃𝕦𝕚𝕤 Ａｎａ Ⓐⓝⓐ ᴀɴᴀ 🅐🅽🅰"), "Ana Luis Ana Ana ana ANA");
        assert_eq!(llano("n\u{303}andu\u{301} 1º ¡qué!"), "ñandú 1º ¡qué!");
        assert_eq!(llano("h\u{336}o\u{336}l\u{336}a\u{200b}\u{7}\u{ffff}"), "hola");
    }
    #[test]
    fn se_corrige_como_se_dice() {
        let l = [serde_json::json!({ "de": "Níght", "como": "nait" }), serde_json::json!({ "de": "gg", "como": "yi yi" }), serde_json::json!({ "de": "", "como": "x" }), serde_json::json!({ "de": "@juan", "como": "" })];
        assert_eq!(pronuncia("NIGHT dice: gg, ggs nightmare night", &l), "nait dice: yi yi, ggs nightmare nait");
        assert_eq!(pronuncia("año 😀 gg", &l), "año 😀 yi yi"); assert_eq!(pronuncia("", &l), "");
    }
    #[test]
    fn siempre_hay_un_nombre_que_decir() {
        assert_eq!(nombre("𝕾𝖔𝖋𝖎✨", "sofi_99"), "Sofi");
        assert_eq!(nombre("꧁༒☬☬༒꧂", "el.rey_mx2010"), "el rey mx");
        assert_eq!(nombre("محمد", "mohamed.live"), "mohamed live");
        assert_eq!(nombre("🔥🔥", "user8273645123"), "alguien");
        assert_eq!(nombre("Ana_2005", "ana"), "Ana 2005");
        assert_eq!(nombre("12345", "user1"), "12345");
        assert_eq!(nombre("", "twitch:pepe"), "pepe");
    }
    #[test]
    fn ningun_mensaje_se_queda_mudo() {
        assert_eq!(frase("hola 😂😂 [laughcry]", true).unwrap(), "hola");
        assert_eq!(frase("😂😂❤️", true).unwrap(), "risas, corazón");
        assert_eq!(frase("[laughcry][wow]", true).unwrap(), "un emoji");
        assert_eq!(frase("🦖", true).unwrap(), "un emoji");
        assert_eq!(frase("????", true).unwrap(), "pregunta");
        assert_eq!(frase("mira https://x.com/a?b=1 ya", true).unwrap(), "mira un enlace ya");
        assert!(frase("...", true).is_err()); assert!(frase("😂", false).is_err());
        assert_eq!(frase("5", true).unwrap(), "5");
    }
}
