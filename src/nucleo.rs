use crate::json::{esc, parse, Value};

pub const DOMAINS: [&str; 6] = ["sensory", "routine", "communication", "focus", "rest", "people"];

#[derive(Clone, Debug)]
pub struct Support { pub name: String, pub domain: String, pub cost: f64, pub restore: f64,
                     pub times: f64, pub helpfulness: f64 }
#[derive(Clone, Debug)]
pub struct Summary { pub kpis: [String; 4], pub items: Vec<(String, String, String)>,
    pub bars: Vec<(String, f64)>, pub note_key: String, pub weekly_cost: f64,
    pub weekly_restore: f64, pub net: f64, pub coverage: usize, pub gaps: Vec<String>, pub balance: i64 }

pub fn analyze(input: &Value) -> Result<Summary, String> {
    let arr = input.get("supports").and_then(|v| v.as_arr()).ok_or("missing supports array")?;
    if arr.is_empty() { return Err("supports must not be empty".into()); }
    let mut supports = Vec::new();
    for s in arr {
        let name = s.get("name").and_then(|v| v.as_str()).filter(|n| !n.trim().is_empty())
            .ok_or("support.name required")?.to_string();
        let domain = s.get("domain").and_then(|v| v.as_str()).ok_or("support.domain required")?.to_string();
        if !DOMAINS.contains(&domain.as_str()) { return Err(format!("unknown domain: {domain}")); }
        let num = |k: &str| s.get(k).and_then(|v| v.as_f64()).ok_or(format!("support.{k} required"));
        let (cost, restore, times, helpfulness) = (num("cost")?, num("restore")?, num("times_per_week")?, num("helpfulness")?);
        if !(0.0..=10.0).contains(&cost) || !(0.0..=10.0).contains(&restore) { return Err("cost/restore must be 0..10".into()); }
        if !(1.0..=14.0).contains(&times) { return Err("times_per_week must be 1..14".into()); }
        if !(1.0..=5.0).contains(&helpfulness) { return Err("helpfulness must be 1..5".into()); }
        supports.push(Support { name, domain, cost, restore, times, helpfulness });
    }
    let weekly_cost: f64 = supports.iter().map(|s| s.cost * s.times).sum();
    let weekly_restore: f64 = supports.iter().map(|s| s.restore * s.times).sum();
    let net = weekly_restore - weekly_cost;
    let gaps: Vec<String> = DOMAINS.iter()
        .filter(|d| !supports.iter().any(|s| &s.domain == *d)).map(|d| d.to_string()).collect();
    let coverage = DOMAINS.len() - gaps.len();
    let balance = if weekly_cost + weekly_restore > 0.0 {
        (100.0 * weekly_restore / (weekly_cost + weekly_restore)).round() as i64 } else { 50 };
    let mut sorted = supports.clone();
    sorted.sort_by(|a, b| b.helpfulness.partial_cmp(&a.helpfulness).unwrap().then(a.name.cmp(&b.name)));
    let items = sorted.iter().map(|s| {
        let n = (s.restore - s.cost) * s.times;
        (s.name.clone(), format!("{} \u{b7} net {}{:.0}/wk", s.domain, if n >= 0.0 { "+" } else { "" }, n),
         format!("{:.0}/5", s.helpfulness))
    }).collect();
    let bars = sorted.iter().map(|s| (s.name.clone(), s.helpfulness)).collect();
    let note_key = if net < 0.0 { "note_load" } else if !gaps.is_empty() { "note_gap" } else { "note_ok" }.to_string();
    Ok(Summary {
        kpis: [supports.len().to_string(),
               format!("{}{:.0}", if net >= 0.0 { "+" } else { "" }, net),
               format!("{coverage}/6"), balance.to_string()],
        items, bars, note_key, weekly_cost, weekly_restore, net, coverage, gaps, balance })
}

pub fn analyze_json(text: &str) -> Result<Summary, String> { analyze(&parse(text)?) }

impl Summary {
    pub fn to_json(&self) -> String {
        let kpis = self.kpis.iter().map(|k| format!("\"{}\"", esc(k))).collect::<Vec<_>>().join(",");
        let items = self.items.iter().map(|(l, d, v)| format!(
            "{{\"label\":\"{}\",\"detail\":\"{}\",\"value\":\"{}\"}}", esc(l), esc(d), esc(v)))
            .collect::<Vec<_>>().join(",");
        let gaps = self.gaps.iter().map(|g| format!("\"{}\"", esc(g))).collect::<Vec<_>>().join(",");
        format!("{{\"kpis\":[{kpis}],\"items\":[{items}],\"note_key\":\"{}\",\"weekly_cost\":{:.0},\"weekly_restore\":{:.0},\"net\":{:.0},\"coverage\":{},\"gaps\":[{gaps}],\"balance\":{}}}",
            self.note_key, self.weekly_cost, self.weekly_restore, self.net, self.coverage, self.balance)
    }
}

pub const DEMO_JSON: &str = "{\"supports\": [{\"name\": \"Noise-cancelling headphones\", \"domain\": \"sensory\", \"cost\": 1, \"restore\": 4, \"times_per_week\": 5, \"helpfulness\": 5}, {\"name\": \"Visual morning routine\", \"domain\": \"routine\", \"cost\": 2, \"restore\": 3, \"times_per_week\": 7, \"helpfulness\": 4}, {\"name\": \"Written instructions at work\", \"domain\": \"communication\", \"cost\": 1, \"restore\": 3, \"times_per_week\": 5, \"helpfulness\": 5}, {\"name\": \"Quiet room breaks\", \"domain\": \"sensory\", \"cost\": 0, \"restore\": 5, \"times_per_week\": 3, \"helpfulness\": 4}, {\"name\": \"Body-doubling sessions\", \"domain\": \"focus\", \"cost\": 3, \"restore\": 2, \"times_per_week\": 2, \"helpfulness\": 3}, {\"name\": \"Sunday rest block\", \"domain\": \"rest\", \"cost\": 0, \"restore\": 6, \"times_per_week\": 1, \"helpfulness\": 5}, {\"name\": \"Check-in with a trusted person\", \"domain\": \"people\", \"cost\": 2, \"restore\": 4, \"times_per_week\": 2, \"helpfulness\": 4}]}";
pub fn demo() -> Summary { analyze_json(DEMO_JSON).expect("demo data is valid") }
