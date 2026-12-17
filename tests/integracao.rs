use ara1179::grafico::grafico;
use ara1179::nucleo::{analyze_json, demo, DEMO_JSON};
use ara1179::web::{handle, PAGE};

#[test] fn demo_kpis() { assert_eq!(demo().kpis, ["7", "+55", "6/6", "72"]); }
#[test] fn demo_energy() { let s = demo(); assert_eq!(s.weekly_cost, 34.0); assert_eq!(s.weekly_restore, 89.0); assert!(s.gaps.is_empty()); }
#[test] fn gap_and_load_notes() {
    let s = analyze_json(r#"{"supports":[{"name":"A","domain":"rest","cost":5,"restore":1,"times_per_week":2,"helpfulness":3}]}"#).unwrap();
    assert_eq!(s.note_key, "note_load"); assert_eq!(s.coverage, 1); assert_eq!(s.gaps.len(), 5);
    let s = analyze_json(r#"{"supports":[{"name":"A","domain":"rest","cost":0,"restore":3,"times_per_week":1,"helpfulness":3}]}"#).unwrap();
    assert_eq!(s.note_key, "note_gap");
}
#[test] fn validation() {
    assert!(analyze_json("{}").is_err());
    assert!(analyze_json(r#"{"supports":[]}"#).is_err());
    assert!(analyze_json(r#"{"supports":[{"name":"A","domain":"mars","cost":0,"restore":1,"times_per_week":1,"helpfulness":3}]}"#).is_err());
    assert!(analyze_json(r#"{"supports":[{"name":"A","domain":"rest","cost":0,"restore":1,"times_per_week":1,"helpfulness":9}]}"#).is_err());
    assert!(analyze_json("{bad").is_err());
}
#[test] fn sorting_by_helpfulness() {
    let s = demo();
    assert_eq!(s.items[0].2, "5/5");
    assert!(s.items.iter().all(|(_, _, v)| v.ends_with("/5")));
}
#[test] fn health_and_demo_endpoints() {
    let (code, _, body) = handle("GET", "/api/health", "");
    assert_eq!(code, 200); assert!(body.contains("\"porta\":11790"));
    let (code, _, body) = handle("GET", "/api/demo", "");
    assert_eq!(code, 200); assert!(body.contains("Noise-cancelling"));
    let (code, _, _) = handle("POST", "/api/plan", DEMO_JSON);
    assert_eq!(code, 200);
    let (code, _, _) = handle("POST", "/api/plan", "{bad");
    assert_eq!(code, 400);
    let (code, _, _) = handle("GET", "/nope", "");
    assert_eq!(code, 404);
}
#[test] fn grafico_deterministic() {
    assert_eq!(grafico(&demo()), grafico(&demo()));
    assert!(grafico(&demo()).contains("ARA 1179"));
}
fn i18n_keys(lang: &str) -> Vec<String> {
    let start = PAGE.find(&format!("{lang}:{{")).unwrap() + lang.len() + 2;
    let seg = &PAGE[start..];
    let end = [seg.find("},"), seg.find("}}")].into_iter().flatten().min().unwrap_or(seg.len());
    let seg = &seg[..end];
    let mut keys = Vec::new();
    for part in seg.split(",") {
        if let Some((k, _)) = part.split_once(":\"") {
            let k = k.trim().trim_start_matches('{');
            if !k.is_empty() && k.chars().all(|c| c.is_alphanumeric() || c == '_') { keys.push(k.to_string()); }
        }
    }
    keys.sort(); keys
}
#[test] fn trilingual_page() {
    let (en, pt, es) = (i18n_keys("en"), i18n_keys("pt"), i18n_keys("es"));
    assert!(en.len() >= 15, "keys: {en:?}");
    assert_eq!(en, pt); assert_eq!(en, es);
    for needle in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "localStorage.getItem(\"ara1179-lang\")||\"en\"",
                   "localStorage.setItem(\"ara1179-lang\""] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
}
#[test] fn trilingual_readmes() {
    let root = env!("CARGO_MANIFEST_DIR");
    let en = std::fs::read_to_string(format!("{root}/README.md")).unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
    assert!(en.contains("does not replace") && en.contains("assets/demo.gif"));
    let pt = std::fs::read_to_string(format!("{root}/README.pt-BR.md")).unwrap();
    assert!(pt.contains("Não substitui") && pt.contains("README.md"));
    let es = std::fs::read_to_string(format!("{root}/README.es.md")).unwrap();
    assert!(es.contains("No sustituye") && es.contains("README.md"));
}
