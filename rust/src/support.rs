//! «Apoyar LiveTok»: los enlaces se leen de support.json en GitHub, así cambian sin publicar
//! una versión nueva. Se guardan 6 horas.
use serde_json::{json, Value};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const URL: &str = "https://raw.githubusercontent.com/nightkronzz/LiveTok-TikTok-Live/main/support.json";
static CACHE: Mutex<Option<(Instant, Value)>> = Mutex::new(None);

fn clean(v: &Value) -> Value {
    let s = |k: &str, max: usize| v.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().chars().take(max).collect::<String>();
    let links: Vec<Value> = v.get("links").and_then(|l| l.as_array()).map(|a| a.iter().filter_map(|l| {
        let url = l.get("url")?.as_str()?.trim();
        if !url.starts_with("https://") || url.len() > 300 { return None; }
        let txt = |k: &str, max: usize| l.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().chars().take(max).collect::<String>();
        let label = txt("label", 40);
        if label.is_empty() { return None; }
        Some(json!({ "label": label, "url": url, "note": txt("note", 120), "icon": txt("icon", 24), "affiliate": l.get("affiliate").and_then(|x| x.as_bool()).unwrap_or(false) }))
    }).take(8).collect()).unwrap_or_default();
    let title = s("title", 60);
    let title = if title.is_empty() { "Apoya LiveTok".to_string() } else { title };
    json!({
        "title": title,
        "text": s("text", 400),
        "links": links,
    })
}

pub async fn get() -> Value {
    if let Some((t, v)) = CACHE.lock().unwrap().as_ref() { if t.elapsed() < Duration::from_secs(6 * 3600) { return v.clone(); } }
    let fetched = async {
        let r = crate::util::http().get(URL).header("User-Agent", concat!("LiveTok/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(8)).send().await.ok()?;
        if !r.status().is_success() { return None; }
        r.json::<Value>().await.ok()
    }.await;
    match fetched {
        Some(v) => { let v = clean(&v); *CACHE.lock().unwrap() = Some((Instant::now(), v.clone())); v }
        None => CACHE.lock().unwrap().as_ref().map(|c| c.1.clone()).unwrap_or_else(|| clean(&json!({}))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filters_bad_links() {
        let v = clean(&json!({ "links": [
            { "label": "Ko-fi", "url": "https://ko-fi.com/x" },
            { "label": "Mal", "url": "http://inseguro.com" },
            { "label": "", "url": "https://sin-nombre.com" },
            { "label": "JS", "url": "javascript:alert(1)" }
        ]}));
        assert_eq!(v["links"].as_array().unwrap().len(), 1);
        assert_eq!(v["title"], "Apoya LiveTok");
    }
}
