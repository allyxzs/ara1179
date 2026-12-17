use crate::nucleo::{analyze_json, demo};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 11790;
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1179 — Neurodiversity Plan</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 12% -10%,#1d0b33,transparent),radial-gradient(800px 520px at 112% 112%,#1d0b33,transparent),#12081f;color:#f3eaff}
.wrap{max-width:1180px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#f3eaff;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#c084fc,#7c3aed);color:#140a10}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#c4b5e3;max-width:760px;line-height:1.55}
.grid{display:grid;grid-template-columns:minmax(280px,420px) 1fr;gap:18px;margin-top:22px}
@media(max-width:860px){.grid{grid-template-columns:1fr}}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35);min-width:0}
.heroart{width:100%;max-width:340px;display:block;margin:auto;filter:drop-shadow(0 0 18px #c084fc55)}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(140px,1fr));gap:14px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px}
.kpi b{font-size:30px;display:block;overflow-wrap:anywhere}.kpi span{color:#c4b5e3;font-size:13px;text-transform:uppercase;letter-spacing:.08em}
.row{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;border-left:6px solid #c084fc}
.row small{color:#c4b5e3}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:rgba(0,0,0,.35);color:#f3eaff;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#c084fc,#7c3aed);color:#140a10;cursor:pointer;margin-top:12px}
.note{color:#c4b5e3;font-size:14px;line-height:1.55;margin-top:18px}
.notecard{border:1px solid #c084fc66;border-radius:18px;padding:14px 16px;margin-top:16px;background:rgba(255,255,255,.05)}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1179</strong></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card"><h2 data-i18n="hero"></h2><svg class="heroart" viewBox="0 0 320 240" aria-hidden="true"><g transform="translate(40,30)"><polygon points="0,18 30,0 60,18 30,36" fill="#c084fc" opacity="0.35"/><polygon points="0,18 30,36 30,62 0,44" fill="#7c3aed" opacity="0.55"/><polygon points="60,18 30,36 30,62 60,44" fill="#7c3aed" opacity="0.3"/></g><g transform="translate(102,30)"><polygon points="0,18 30,0 60,18 30,36" fill="#c084fc" opacity="0.50"/><polygon points="0,18 30,36 30,62 0,44" fill="#7c3aed" opacity="0.55"/><polygon points="60,18 30,36 30,62 60,44" fill="#7c3aed" opacity="0.3"/></g><g transform="translate(164,30)"><polygon points="0,18 30,0 60,18 30,36" fill="#c084fc" opacity="0.65"/><polygon points="0,18 30,36 30,62 0,44" fill="#7c3aed" opacity="0.55"/><polygon points="60,18 30,36 30,62 60,44" fill="#7c3aed" opacity="0.3"/></g><g transform="translate(226,30)"><polygon points="0,18 30,0 60,18 30,36" fill="#c084fc" opacity="0.80"/><polygon points="0,18 30,36 30,62 0,44" fill="#7c3aed" opacity="0.55"/><polygon points="60,18 30,36 30,62 60,44" fill="#7c3aed" opacity="0.3"/></g><g transform="translate(70,82)"><polygon points="0,18 30,0 60,18 30,36" fill="#c084fc" opacity="0.35"/><polygon points="0,18 30,36 30,62 0,44" fill="#7c3aed" opacity="0.55"/><polygon points="60,18 30,36 30,62 60,44" fill="#7c3aed" opacity="0.3"/></g><g transform="translate(132,82)"><polygon points="0,18 30,0 60,18 30,36" fill="#c084fc" opacity="0.50"/><polygon points="0,18 30,36 30,62 0,44" fill="#7c3aed" opacity="0.55"/><polygon points="60,18 30,36 30,62 60,44" fill="#7c3aed" opacity="0.3"/></g><g transform="translate(194,82)"><polygon points="0,18 30,0 60,18 30,36" fill="#c084fc" opacity="0.65"/><polygon points="0,18 30,36 30,62 0,44" fill="#7c3aed" opacity="0.55"/><polygon points="60,18 30,36 30,62 60,44" fill="#7c3aed" opacity="0.3"/></g><g transform="translate(256,82)"><polygon points="0,18 30,0 60,18 30,36" fill="#c084fc" opacity="0.80"/><polygon points="0,18 30,36 30,62 0,44" fill="#7c3aed" opacity="0.55"/><polygon points="60,18 30,36 30,62 60,44" fill="#7c3aed" opacity="0.3"/></g><g transform="translate(40,134)"><polygon points="0,18 30,0 60,18 30,36" fill="#c084fc" opacity="0.35"/><polygon points="0,18 30,36 30,62 0,44" fill="#7c3aed" opacity="0.55"/><polygon points="60,18 30,36 30,62 60,44" fill="#7c3aed" opacity="0.3"/></g><g transform="translate(102,134)"><polygon points="0,18 30,0 60,18 30,36" fill="#c084fc" opacity="0.50"/><polygon points="0,18 30,36 30,62 0,44" fill="#7c3aed" opacity="0.55"/><polygon points="60,18 30,36 30,62 60,44" fill="#7c3aed" opacity="0.3"/></g><g transform="translate(164,134)"><polygon points="0,18 30,0 60,18 30,36" fill="#c084fc" opacity="0.65"/><polygon points="0,18 30,36 30,62 0,44" fill="#7c3aed" opacity="0.55"/><polygon points="60,18 30,36 30,62 60,44" fill="#7c3aed" opacity="0.3"/></g><g transform="translate(226,134)"><polygon points="0,18 30,0 60,18 30,36" fill="#c084fc" opacity="0.80"/><polygon points="0,18 30,36 30,62 0,44" fill="#7c3aed" opacity="0.55"/><polygon points="60,18 30,36 30,62 60,44" fill="#7c3aed" opacity="0.3"/></g></svg>
<div class="notecard"><strong data-i18n="note_label"></strong><p id="note" class="note" style="margin:6px 0 0"></p></div></section>
<section class="card"><h2 data-i18n="indicators"></h2><div class="kpis">
<div class="kpi"><span data-i18n="k1"></span><b id="k1">–</b></div>
<div class="kpi"><span data-i18n="k2"></span><b id="k2">–</b></div>
<div class="kpi"><span data-i18n="k3"></span><b id="k3">–</b></div>
<div class="kpi"><span data-i18n="k4"></span><b id="k4">–</b></div></div>
<h2 data-i18n="list"></h2><div id="items"></div></section>
</div>
<section class="card" style="margin-top:18px"><h2 data-i18n="try_"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button>
<p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p>
</div>
<script>
const I18N={en:{title:"Neurodiversity Plan",subtitle:"Map supports across sensory, routine, communication, focus, rest and people — weekly energy cost, restore and coverage gaps, privately on your machine.",indicators:"Indicators",try_:"Try with your data",tryhint:"Paste JSON like the example file and analyze locally. Nothing leaves this machine.",analyze:"Analyze",limits:"Honest limits: a private, local planning aid shaped by the person it serves. It does not replace professional, medical or psychological support, diagnosis or workplace/school accommodations processes.",ok:"Updated.",err:"Invalid JSON or data.",hero:"Isometric support map",k1:"Supports",k2:"Net energy / week",k3:"Domains covered",k4:"Balance score",list:"Supports by helpfulness",note_label:"Gentle note",note_gap:"Some domains have no support yet — add one small thing, only if it helps.",note_load:"Weekly cost is above restore — consider lightening or adding rest.",note_ok:"Cost and restore look balanced this week."},pt:{title:"Plano de Neurodiversidade",subtitle:"Mapeie apoios em sensorial, rotina, comunicação, foco, descanso e pessoas — custo e recuperação de energia semanal e lacunas de cobertura, em privado na sua máquina.",indicators:"Indicadores",try_:"Experimente com seus dados",tryhint:"Cole JSON como o arquivo de exemplo e analise localmente. Nada sai desta máquina.",analyze:"Analisar",limits:"Limites honestos: um apoio local e privado de planejamento, moldado pela pessoa a quem serve. Não substitui apoio profissional, médico ou psicológico, diagnóstico nem processos de adaptação no trabalho/escola.",ok:"Atualizado.",err:"JSON ou dados inválidos.",hero:"Mapa isométrico de apoios",k1:"Apoios",k2:"Energia líquida / semana",k3:"Domínios cobertos",k4:"Equilíbrio",list:"Apoios por utilidade",note_label:"Nota gentil",note_gap:"Alguns domínios ainda não têm apoio — adicione algo pequeno, só se ajudar.",note_load:"O custo semanal está acima da recuperação — considere aliviar ou descansar mais.",note_ok:"Custo e recuperação parecem equilibrados nesta semana."},es:{title:"Plan de Neurodivergencia",subtitle:"Mapea apoyos en lo sensorial, la rutina, la comunicación, el enfoque, el descanso y las personas: costo y recuperación de energía semanal y vacíos de cobertura, en privado en tu máquina.",indicators:"Indicadores",try_:"Prueba con tus datos",tryhint:"Pega JSON como el archivo de ejemplo y analiza localmente. Nada sale de esta máquina.",analyze:"Analizar",limits:"Límites honestos: una ayuda local y privada de planificación, moldeada por la persona a la que sirve. No sustituye el apoyo profesional, médico o psicológico, el diagnóstico ni los procesos de adaptación laboral/escolar.",ok:"Actualizado.",err:"JSON o datos no válidos.",hero:"Mapa isométrico de apoyos",k1:"Apoyos",k2:"Energía neta / semana",k3:"Dominios cubiertos",k4:"Equilibrio",list:"Apoyos por utilidad",note_label:"Nota amable",note_gap:"Algunos dominios aún no tienen apoyo: añade algo pequeño, solo si ayuda.",note_load:"El costo semanal supera la recuperación: considera aliviar o descansar más.",note_ok:"Costo y recuperación se ven equilibrados esta semana."}};
let lang=localStorage.getItem("ara1179-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function esc(s){return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const d=data;
 ["k1","k2","k3","k4"].forEach((k,i)=>document.getElementById(k).textContent=d.kpis[i]);
 document.getElementById("note").textContent=I18N[lang][d.note_key]||"";
 document.getElementById("items").innerHTML=d.items.map(it=>'<div class="row"><span><strong>'+esc(it.label)+'</strong><br><small>'+esc(it.detail)+'</small></span><strong>'+esc(it.value)+'</strong></div>').join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1179-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({"supports": [{"name": "Noise-cancelling headphones", "domain": "sensory", "cost": 1, "restore": 4, "times_per_week": 5, "helpfulness": 5}, {"name": "Visual morning routine", "domain": "routine", "cost": 2, "restore": 3, "times_per_week": 7, "helpfulness": 4}, {"name": "Written instructions at work", "domain": "communication", "cost": 1, "restore": 3, "times_per_week": 5, "helpfulness": 5}, {"name": "Quiet room breaks", "domain": "sensory", "cost": 0, "restore": 5, "times_per_week": 3, "helpfulness": 4}, {"name": "Body-doubling sessions", "domain": "focus", "cost": 3, "restore": 2, "times_per_week": 2, "helpfulness": 3}, {"name": "Sunday rest block", "domain": "rest", "cost": 0, "restore": 6, "times_per_week": 1, "helpfulness": 5}, {"name": "Check-in with a trusted person", "domain": "people", "cost": 2, "restore": 4, "times_per_week": 2, "helpfulness": 4}]},null,2);
apply();
</script></body></html>
"##;

pub fn health_json() -> String { format!("{{\"ok\":true,\"agente\":\"ara1179\",\"porta\":{PORT}}}") }

pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (200, "application/json", health_json()),
        ("GET", "/api/demo") => (200, "application/json", demo().to_json()),
        ("POST", "/api/plan") => match analyze_json(body) {
            Ok(s) => (200, "application/json", s.to_json()),
            Err(e) => (400, "application/json", format!("{{\"error\":\"{}\"}}", crate::json::esc(&e))),
        },
        _ => (404, "application/json", "{\"error\":\"not found\"}".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1179 at http://127.0.0.1:{PORT}");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        std::thread::spawn(move || {
            let mut buf = Vec::new(); let mut chunk = [0u8; 4096];
            let mut header_end = None; let mut content_length = 0usize;
            loop {
                match stream.read(&mut chunk) { Ok(0) => break, Ok(n) => buf.extend_from_slice(&chunk[..n]), Err(_) => return }
                if header_end.is_none() {
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        header_end = Some(pos + 4);
                        let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for line in head.lines() {
                            if let Some(v) = line.strip_prefix("content-length:") {
                                content_length = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(he) = header_end { if buf.len() >= he + content_length { break; } }
            }
            let text = String::from_utf8_lossy(&buf).to_string();
            let mut parts = text.splitn(2, "\r\n\r\n");
            let head = parts.next().unwrap_or("");
            let body = parts.next().unwrap_or("");
            let mut it = head.split_whitespace();
            let method = it.next().unwrap_or("GET");
            let path = it.next().unwrap_or("/");
            let (code, ctype, resp) = handle(method, path, body);
            let reason = match code { 200 => "OK", 400 => "Bad Request", _ => "Not Found" };
            let _ = write!(stream, "HTTP/1.1 {code} {reason}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp}", resp.len());
        });
    }
    Ok(())
}
