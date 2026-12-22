//! Catálogo completo de regalos de TikTok LIVE.
//! - Copia incluida en la app (gifts-catalog.json) para funcionar sin internet.
//! - Al arrancar se actualiza desde TikTok (endpoint público webcast/gift/list) como mucho una vez al día.
use crate::store::data_dir;
use crate::util::*;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

const DAY: i64 = 24 * 3600 * 1000;
const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Safari/537.36";

async fn fetch_lang(lang: &str) -> anyhow::Result<Vec<Value>> {
    let r = http().get("https://webcast.tiktok.com/webcast/gift/list/").query(&[
        ("aid", "1988"), ("app_language", lang), ("app_name", "tiktok_web"), ("browser_language", lang), ("browser_name", "Mozilla"),
        ("browser_platform", "Win32"), ("device_platform", "web_pc"), ("webcast_language", lang),
    ]).header("User-Agent", UA).timeout(std::time::Duration::from_secs(20)).send().await?;
    if !r.status().is_success() { anyhow::bail!("HTTP {}", r.status().as_u16()); }
    let j: Value = r.json().await?;
    let gifts = arr(&j["data"]["gifts"]).to_vec();
    if gifts.is_empty() { anyhow::bail!("TikTok no devolvió regalos"); }
    Ok(gifts)
}
fn pic(g: &Value) -> Value { let a = &g["image"]["url_list"][0]; if truthy(a) { a.clone() } else { let b = &g["icon"]["url_list"][0]; if truthy(b) { b.clone() } else { json!("") } } }

pub async fn fetch_catalog() -> anyhow::Result<Vec<Value>> {
    let (es, en) = tokio::join!(fetch_lang("es"), fetch_lang("en"));
    let es = es?; let en = en.unwrap_or_default();
    let en_name: HashMap<String, String> = en.iter().map(|g| (js(&g["id"]), js(&g["name"]))).collect();
    let mut out: Vec<Value> = es.iter().filter(|g| truthy(&g["name"]) && n0(&g["diamond_count"]) > 0.0).map(|g| json!({
        "id": g["id"], "name": js(&g["name"]).trim(), "en": en_name.get(&js(&g["id"])).map(|s| s.trim().to_string()).unwrap_or_default(),
        "coins": g["diamond_count"], "image": pic(g), "combo": truthy(&g["combo"]) || n0(&g["type"]) == 1.0
    })).collect();
    sort_gifts(&mut out);
    Ok(out)
}
/// Por monedas y luego por nombre con la ordenación de Unicode (ICU) para español, igual que localeCompare(b, 'es').
pub fn sort_gifts(v: &mut [Value]) {
    v.sort_by(|a, b| n0(&a["coins"]).partial_cmp(&n0(&b["coins"])).unwrap_or(std::cmp::Ordering::Equal).then_with(|| collate_es(&js(&a["name"]), &js(&b["name"]))));
}
pub fn collate_es(a: &str, b: &str) -> std::cmp::Ordering {
    thread_local! {
        static C: icu_collator::Collator = icu_collator::Collator::try_new(&icu_locid::locale!("es").into(), icu_collator::CollatorOptions::new()).expect("collator");
    }
    C.with(|c| c.compare(a, b))
}

fn read(p: std::path::PathBuf) -> Option<Value> {
    let j: Value = serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()?;
    if arr(&j["gifts"]).is_empty() { None } else { Some(j) }
}
/// Catálogo disponible ahora mismo (el más reciente entre el guardado y el incluido en la app).
pub fn load_catalog() -> Value {
    let a = read(data_dir().join("gifts-catalog.json"));
    let b = crate::assets::text("recursos/gifts-catalog.json").and_then(|s| serde_json::from_str::<Value>(&s).ok()).filter(|j| !arr(&j["gifts"]).is_empty());
    match (a, b) {
        (Some(a), Some(b)) => if n0(&a["updated"]) >= n0(&b["updated"]) { a } else { b },
        (Some(a), None) => a, (None, Some(b)) => b, _ => json!({ "updated": 0, "gifts": [] }),
    }
}
/// Actualiza desde TikTok si tiene más de un día (o si force). None si no cambió.
pub async fn refresh_catalog(force: bool) -> anyhow::Result<Option<Value>> {
    let cur = load_catalog();
    if !force && now_ms() - (n0(&cur["updated"]) as i64) < DAY { return Ok(None); }
    let gifts = fetch_catalog().await?;
    let data = json!({ "updated": now_ms(), "gifts": gifts });
    let _ = std::fs::create_dir_all(data_dir());
    let f = data_dir().join("gifts-catalog.json");
    std::fs::write(f.with_extension("json.tmp"), data.to_string())?;
    std::fs::rename(f.with_extension("json.tmp"), f)?;
    Ok(Some(data))
}

/// Índice nombre (es/en, minúsculas, también sin/con «s» final) → ids.
pub fn build_index(gifts: &[Value]) -> HashMap<String, HashSet<String>> {
    let mut idx: HashMap<String, HashSet<String>> = HashMap::new();
    let mut put = |k: String, id: String| { idx.entry(k).or_default().insert(id); };
    for g in gifts {
        let id = js(&g["id"]);
        for k in [&g["name"], &g["en"]] {
            if !truthy(k) { continue; }
            let k = js(k).to_lowercase().trim().to_string();
            let alt = match k.strip_suffix('s') { Some(x) => x.to_string(), None => format!("{k}s") };
            put(k, id.clone()); put(alt, id.clone());
        }
    }
    idx
}
