//! Encuentra la canción que alguien pide en el chat, aunque la escriba mal o no ponga el artista.
//! Se preguntan los buscadores públicos de Deezer e iTunes (sin cuenta ni clave) y se compara cada resultado con lo que
//! se escribió: gana el que más se parece, no el primero de la lista.
use crate::util::*;
use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::Value;
use std::time::Duration;

#[derive(Clone, Default, Debug)]
pub struct Cancion { pub title: String, pub artist: String, pub image: String, pub uri: String, pub secs: f64, /** 0 a 1 */ pub pop: f64, pub explicit: bool }

// ---------------------------------------------------------------- comparar
/// Palabras sin tildes, signos ni mayúsculas.
fn palabras(s: &str) -> Vec<String> {
    locale_key(&crate::habla::llano(s).to_lowercase()).chars().filter(|c| !"'’`´".contains(*c)).map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect::<String>().split_whitespace().map(String::from).collect()
}
/// Cómo suena una palabra: «lijera» y «ligera», «turiso» y «turizo» o «rapsodi» y «rhapsody» quedan iguales.
fn suena(s: &str) -> String {
    let mut t = s.replace("ch", "ç");
    for (a, b) in [("qu", "k"), ("ph", "f"), ("ce", "se"), ("ci", "si"), ("ge", "je"), ("gi", "ji"), ("c", "k"), ("z", "s"), ("v", "b"), ("h", ""), ("ll", "y"), ("y", "i"), ("w", "u")] { t = t.replace(a, b); }
    let mut o = String::new(); for c in t.chars() { if !o.ends_with(c) { o.push(c); } } o
}
fn distancia(a: &str, b: &str) -> f64 {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.is_empty() || b.is_empty() { return 0.0; }
    let mut f: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut d = f[0]; f[0] = i;
        for j in 1..=b.len() { let x = f[j]; f[j] = (d + usize::from(a[i - 1] != b[j - 1])).min(x + 1).min(f[j - 1] + 1); d = x; }
    }
    1.0 - f[b.len()] as f64 / a.len().max(b.len()) as f64
}
/// Cuánto se parecen dos palabras (0 = son otra).
fn parecido(a: &str, b: &str) -> f64 {
    if a == b { return 1.0; }
    let (x, y) = (suena(a), suena(b));
    if x == y && !x.is_empty() { return 0.95; }
    if a.chars().count().min(b.chars().count()) <= 3 { return 0.0; }
    if a.chars().count() >= 4 && b.starts_with(a) { return 0.85; }
    let r = distancia(a, b).max(distancia(&x, &y) - 0.03);
    if r >= 0.78 { r } else { 0.0 }
}
fn peso(p: &str) -> f64 { if ["de", "la", "el", "los", "las", "lo", "y", "e", "a", "en", "con", "por", "un", "una", "mi", "tu", "del", "al", "the", "of", "and", "to", "in", "feat", "ft", "x"].contains(&p) { 0.25 } else { 1.0 } }
/// Las palabras y cada dos seguidas juntas: «karolg» es «karol g».
fn y_juntas(p: &[String]) -> Vec<String> { p.iter().cloned().chain(p.windows(2).map(|w| w.concat())).collect() }
/// Qué parte de «que» aparece en «donde» (0 a 1).
fn cubre(que: &[String], donde: &[String]) -> f64 {
    let d = y_juntas(donde);
    let mejor = |p: &str| d.iter().map(|x| parecido(p, x)).fold(0.0, f64::max);
    let mut m: Vec<f64> = que.iter().map(|p| mejor(p)).collect();
    for i in 1..que.len() { let j = mejor(&(que[i - 1].clone() + &que[i])); if j >= 0.9 { m[i - 1] = m[i - 1].max(j); m[i] = m[i].max(j); } }
    let total: f64 = que.iter().map(|p| peso(p)).sum();
    if total == 0.0 { 0.0 } else { que.iter().zip(&m).map(|(p, m)| peso(p) * m).sum::<f64>() / total }
}
/// El título sin lo que va entre paréntesis ni «Remasterizado 2007».
pub fn nucleo(t: &str) -> String {
    static R: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)\s*[\(\[].*?[\)\]]|\s+-?\s*(?:remaster\w*|en vivo|live|feat\.?|ft\.?)\b.*$").unwrap());
    let n = R.replace_all(t, "").trim().to_string(); if n.is_empty() { t.trim().to_string() } else { n }
}
/// Versiones que nadie quiere si no las pide.
fn resta(titulo: &str, pedido: &str) -> f64 {
    const MUCHO: [&str; 14] = ["karaoke", "instrumental", "tribute", "tributo", "made popular", "originally performed", "lullaby", "lullabies", "playback", "rendition", "backing", "music box", "8 bit", "twinkle"];
    const POCO: [&str; 16] = ["cover", "live", "en vivo", "en directo", "remix", "sped up", "speed up", "slowed", "nightcore", "acoustic", "acustico", "acustica", "piano", "version", "mashup", "8d"];
    let (t, p) = (format!(" {titulo} "), format!(" {pedido} "));
    let sobra = |l: &[&str]| l.iter().any(|w| { let w = format!(" {w} "); t.contains(&w) && !p.contains(&w) });
    if sobra(&MUCHO) { 0.4 } else if sobra(&POCO) { 0.15 } else { 0.0 }
}
/// (parecido total, qué parte del pedido aparece). `i` = puesto en el que salió.
fn puntua(pedido: &str, c: &Cancion, i: usize) -> (f64, f64) {
    let (q, t, n, a) = (palabras(pedido), palabras(&c.title), palabras(&nucleo(&c.title)), palabras(&c.artist));
    let todo: Vec<String> = t.iter().chain(&a).cloned().collect();
    let cub = cubre(&q, &todo);
    (0.55 * cub + 0.2 * cubre(&n, &q) + 0.2 * c.pop.clamp(0.0, 1.0) + 0.05 * (1.0 - i.min(10) as f64 / 10.0) - resta(&todo.join(" "), &q.join(" ")), cub)
}
pub fn misma(a: &Cancion, b: &Cancion) -> bool { palabras(&nucleo(&a.title)) == palabras(&nucleo(&b.title)) && cubre(&palabras(&a.artist), &palabras(&b.artist)).max(cubre(&palabras(&b.artist), &palabras(&a.artist))) >= 0.6 }

/// Lo que más se parece de varias listas ya ordenadas por su buscador.
pub fn mejor(pedidos: &[String], listas: &[Vec<Cancion>], minimo: f64) -> Option<Cancion> {
    let mut v: Vec<(f64, &Cancion)> = vec![];
    for l in listas { for (i, c) in l.iter().enumerate() {
        let (p, cub) = pedidos.iter().map(|q| puntua(q, c, i)).fold((f64::MIN, 0.0), |m, x| if x.0 > m.0 { x } else { m });
        if cub >= 0.6 && p >= minimo { v.push((p, c)); }
    } }
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    v.first().map(|x| x.1.clone())
}
/// Con el contenido explícito apagado se busca la versión limpia de la misma canción; nunca se pone otra distinta.
pub fn permitida(c: Cancion, listas: &[Vec<Cancion>], explicitas: bool) -> Result<Cancion, String> {
    if explicitas || !c.explicit { return Ok(c); }
    listas.iter().flatten().find(|x| !x.explicit && misma(x, &c) && resta(&palabras(&x.title).join(" "), &palabras(&c.title).join(" ")) == 0.0).cloned()
        .ok_or_else(|| format!("«{}» está marcada como explícita y no se puede pedir", cut(&nucleo(&c.title), 60)))
}

// ---------------------------------------------------------------- lo que escribió
/// Lo que escribió y, si traía relleno («pon la canción de…»), también sin él. Se prueban las dos: hay canciones que se llaman «La canción».
pub fn pedidos(q: &str) -> Vec<String> {
    static RELLENO: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)^(?:(?:por\s?fa(?:vor|s)?|porfis|plis|please|hola|bro|oye)[\s,]+)*(?:(?:(?:me\s+)?(?:puedes|podr[ií]as|puede)\s+)?(?:pon(?:me|er|erme|gan|ga|le|nos|es)?|pones?me|toca(?:me|r)?|reproduce|play|quiero(?:\s+(?:escuchar|o[ií]r))?)\s+)?(?:(?:(?:la|el|una|un|esa|ese|otra)\s+)?(?:canci[oó]n|tema|temazo|rola|m[uú]sica)\s+(?:(?:de|que\s+se\s+llama|llamada|titulada)\s+)?)?").unwrap());
    static FINAL: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)[\s,]+(?:por\s?fa(?:vor|s)?|porfis|plis|please|gracias|bro|xfa)[\s.!]*$").unwrap());
    let q = crate::habla::llano(q).chars().map(|c| if c.is_alphanumeric() || " '’&.,-$!?".contains(c) { c } else { ' ' }).collect::<String>();
    let q = cut(&q.split_whitespace().collect::<Vec<_>>().join(" "), 100);
    let sin = RELLENO.replace(&FINAL.replace(&q, ""), "").trim().to_string();
    let mut v = vec![q.clone()];
    if !sin.is_empty() && sin != q && sin.chars().any(char::is_alphanumeric) { v.push(sin); }
    v.retain(|x| x.chars().any(char::is_alphanumeric));
    v
}

// ---------------------------------------------------------------- buscadores
async fn pide(url: &str, q: &[(&str, &str)]) -> Value {
    let Ok(r) = http().get(url).query(q).timeout(Duration::from_secs(5)).send().await else { return Value::Null };
    r.json().await.unwrap_or(Value::Null)
}
fn de_deezer(j: &Value) -> Vec<Cancion> {
    arr(&j["data"]).iter().map(|t| Cancion { title: js(&t["title"]), artist: js(&t["artist"]["name"]), image: so(&t["album"]["cover_medium"], ""), uri: String::new(), secs: n0(&t["duration"]), pop: n0(&t["rank"]) / 1e6, explicit: truthy(&t["explicit_lyrics"]) }).collect()
}
fn de_itunes(j: &Value) -> Vec<Cancion> {
    // iTunes no dice cuánto se escucha cada una: vale el orden en que salen.
    arr(&j["results"]).iter().filter(|t| truthy(&t["trackName"])).enumerate().map(|(i, t)| Cancion { title: js(&t["trackName"]), artist: js(&t["artistName"]), image: so(&t["artworkUrl100"], "").replace("100x100", "250x250"), uri: String::new(), secs: (n0(&t["trackTimeMillis"]) / 1000.0).round(), pop: (0.55 - 0.04 * i as f64).max(0.1), explicit: js(&t["trackExplicitness"]) == "explicit" }).collect()
}
/// Con menos parecido que esto no se adivina: se busca tal cual en YouTube, que también corrige lo mal escrito.
const SEGURA: f64 = 0.68;
/// La canción que es, y las listas de donde salió. None = no está clara.
pub async fn busca(pedidos: &[String]) -> (Option<Cancion>, Vec<Vec<Cancion>>) {
    let mut listas: Vec<Vec<Cancion>> = futures_util::future::join_all(pedidos.iter().map(|q| async move { de_deezer(&pide("https://api.deezer.com/search", &[("limit", "25"), ("q", q)]).await) })).await;
    let c = mejor(pedidos, &listas, 0.82);
    if c.is_some() { return (c, listas); }
    // iTunes solo admite unas 20 búsquedas por minuto: se le pregunta cuando Deezer no lo deja claro.
    if let Some(q) = pedidos.last() { listas.push(de_itunes(&pide("https://itunes.apple.com/search", &[("entity", "song"), ("country", "MX"), ("limit", "15"), ("term", q)]).await)); }
    (mejor(pedidos, &listas, SEGURA), listas)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn c(t: &str, a: &str, pop: f64) -> Cancion { Cancion { title: t.into(), artist: a.into(), pop, ..Default::default() } }
    fn gana(q: &str, l: Vec<Cancion>) -> String { mejor(&pedidos(q), &[l], SEGURA).map_or("—".into(), |x| format!("{} · {}", x.title, x.artist)) }
    #[test]
    fn encuentra_lo_mal_escrito() {
        assert_eq!(gana("despasito", vec![c("Despacito (Remix)", "Luis Fonsi", 0.58), c("Despacito", "Luis Fonsi", 0.84)]), "Despacito · Luis Fonsi");
        assert_eq!(gana("la bachata manuel turiso", vec![c("La Bachata", "Manuel Turizo", 0.77)]), "La Bachata · Manuel Turizo");
        assert_eq!(gana("provensa karolg", vec![c("PROVENZA", "Twinkle Twinkle Little Rock Star", 0.02), c("Marcas da Promessa (Playback)", "Karoly Leal", 0.02), c("PROVENZA", "KAROL G", 0.55)]), "PROVENZA · KAROL G");
        assert_eq!(gana("bohemian rapsodi", vec![c("Bohemian Rhapsody (Live Aid)", "Queen", 0.62), c("Bohemian Rapsody", "Vocal Six", 0.03), c("Bohemian Rhapsody", "Queen", 0.51)]), "Bohemian Rhapsody · Queen");
        assert_eq!(gana("si antes te ubiera conosido", vec![c("Si Antes Te Hubiera Conocido", "KAROL G", 0.98)]), "Si Antes Te Hubiera Conocido · KAROL G");
        assert_eq!(gana("de musica lijera", vec![c("De Música Ligera Remasterizado 2007", "Soda Stereo", 0.64)]), "De Música Ligera Remasterizado 2007 · Soda Stereo");
        assert_eq!(gana("lala mike towers", vec![c("LALA (Instrumental)", "Myke Towers", 0.06), c("LALA", "Myke Towers", 0.72)]), "LALA · Myke Towers");
        assert_eq!(gana("hips dont lai", vec![c("Hips Don't Lie (feat. Wyclef Jean)", "Shakira", 0.88)]), "Hips Don't Lie (feat. Wyclef Jean) · Shakira");
        assert_eq!(gana("quevedo sesion", vec![c("LB Music Session#5", "Quevedo", 0.11), c("Quevedo: Bzrp Music Sessions, Vol. 52/66", "Bizarrap", 0.76)]), "Quevedo: Bzrp Music Sessions, Vol. 52/66 · Bizarrap");
    }
    #[test]
    fn sin_artista_pone_la_conocida() {
        assert_eq!(gana("la botella", vec![c("El Baile De La Botella", "Joe Luciano", 0.4), c("La Botella", "Enrique Iglesias", 0.38), c("La Botella", "Mach & Daddy", 0.52)]), "La Botella · Mach & Daddy");
        assert_eq!(gana("tarot", vec![c("Taro", "alt-J", 0.65), c("Tarot", "Bad Bunny", 0.63), c("Tarot", "Ricardo Arjona", 0.08)]), "Tarot · Bad Bunny");
        assert_eq!(gana("ella baila sola", vec![c("Lo echamos a suertes", "Ella baila sola", 0.39), c("Ella Baila Sola", "Eslabon Armado", 0.74)]), "Ella Baila Sola · Eslabon Armado");
        assert_eq!(gana("gata only", vec![c("Gata Only Piano rendition of Cris Mj, FloyyMenor", "The Lullabeats", 0.64), c("Gata Only (Remix)", "FloyyMenor", 0.74), c("Gata Only", "FloyyMenor", 0.92)]), "Gata Only · FloyyMenor");
        assert_eq!(gana("gata only remix", vec![c("Gata Only", "FloyyMenor", 0.92), c("Gata Only (Remix)", "FloyyMenor", 0.74)]), "Gata Only (Remix) · FloyyMenor");
        assert_eq!(gana("shakira", vec![c("TQG", "KAROL G", 0.86), c("Dai Dai", "Shakira", 0.99)]), "Dai Dai · Shakira");
    }
    #[test]
    fn si_no_esta_clara_no_se_inventa() {
        assert_eq!(gana("blinding laits", vec![c("Longing That Lasts Forever", "Blissing Stratus", 0.02), c("Taking Sides", "Hidden Hospitals", 0.55)]), "—");
        assert_eq!(gana("smels like tin spirit", vec![c("Smell Like Ten Spirit", "Italian Secret Service", 0.13), c("Smells Like Teen Spirit (Instrumental)", "Richard Cheese", 0.02)]), "—");
    }
    #[test]
    fn quita_el_relleno_sin_romper_titulos() {
        assert_eq!(pedidos("pon la canción de despacito porfa").last().unwrap(), "despacito");
        assert_eq!(pedidos("la botella"), ["la botella"]);
        assert_eq!(pedidos("de musica ligera"), ["de musica ligera"]);
        assert_eq!(gana("la cancion bad bunny", vec![c("Dai Dai", "Bad Bunny", 0.99), c("LA CANCIÓN", "J Balvin & Bad Bunny", 0.8)]), "LA CANCIÓN · J Balvin & Bad Bunny");
        assert!(pedidos("🔥🔥").is_empty());
    }
    #[test]
    fn explicita_nunca_cambia_de_cancion() {
        let e = Cancion { explicit: true, ..c("Tarot", "Bad Bunny", 0.6) };
        assert!(permitida(e.clone(), &[vec![c("Tarot", "Ricardo Arjona", 0.1)]], false).is_err());
        assert!(!permitida(e.clone(), &[vec![c("Tarot", "Bad Bunny", 0.1)]], false).unwrap().explicit);
        assert!(permitida(e, &[], true).is_ok());
    }
    /// Con internet: cargo test --features prueba -- --ignored canciones --nocapture
    #[tokio::test]
    #[ignore]
    async fn en_linea() {
        for q in ["despasito", "la bachata manuel turiso", "provensa karolg", "gata only", "ferxo 100", "bohemian rapsodi", "blinding laits", "hips dont lai", "una noche en medellin", "la botella", "monaco bad buni", "columbia", "tarot", "un x100to", "de musica lijera", "smels like tin spirit", "ella baila sola", "pepas", "lala mike towers", "quevedo sesion", "que onda perdida", "gasolina", "el rey vicente", "pon la cancion de titanic porfa", "tusa", "lamento boliviano"] {
            let (c, l) = busca(&pedidos(q)).await;
            println!("{q:32} → {}", c.map_or("(tal cual en YouTube)".into(), |c| format!("{} · {}{}", c.title, c.artist, if permitida(c.clone(), &l, false).is_err() { " [explícita]" } else { "" })));
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }
}
