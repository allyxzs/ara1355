//! Local HTTP server (127.0.0.1 only) + pure routing for tests.

use crate::json::{escape, parse};
use crate::nucleo::{curate, demo, parse_input, result_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Craft Curator</title>
<style>
*{box-sizing:border-box}
body{margin:0;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;background:radial-gradient(1000px 600px at 15% -10%,#5a2a1c,transparent),linear-gradient(160deg,#221310,#140d0b 60%,#1d120e);color:#f7f2ea;min-height:100vh}
.wrap{max-width:1180px;margin:0 auto;padding:28px 20px 48px}
.awning{height:34px;background:repeating-linear-gradient(90deg,#e2725b 0 64px,#f7e8d8 64px 128px);box-shadow:0 10px 30px rgba(0,0,0,.4)}
.top{display:flex;flex-wrap:wrap;gap:16px;align-items:center;justify-content:space-between}
.brand{display:flex;gap:14px;align-items:center;flex-wrap:wrap}
.badge{background:linear-gradient(135deg,#e2725b,#f2b880);color:#1c1008;font-weight:800;border-radius:999px;padding:8px 16px;letter-spacing:.06em}
h1{font-size:clamp(28px,5vw,52px);margin:0;line-height:1.05}
.sub{color:#e8dccb;opacity:.85;max-width:720px;font-size:17px;line-height:1.5}
.langs{display:flex;gap:8px;flex-wrap:wrap}
.langs button,.pill{border:1px solid rgba(255,255,255,.35);background:rgba(255,255,255,.08);color:#fff;border-radius:999px;padding:9px 18px;font-weight:700;cursor:pointer;backdrop-filter:blur(8px)}
.langs button.on{background:#e2725b;color:#1c1008;border-color:#e2725b}
.hero{margin:26px 0;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.16);border-radius:28px;padding:26px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35);position:relative;overflow:hidden}
.hero h2{margin:0 0 18px;font-size:20px;letter-spacing:.04em;text-transform:uppercase;color:#e2725b}
.metrics{display:flex;flex-wrap:wrap;gap:16px}
.metric{flex:1 1 180px;background:rgba(0,0,0,.28);border:1px solid rgba(255,255,255,.14);border-radius:20px;padding:18px}
.metric b{display:block;font-size:clamp(34px,6vw,56px);line-height:1;color:#fff}
.metric span{color:#e8dccb;opacity:.85;font-size:14px}
.panel{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.15);border-radius:24px;padding:22px;backdrop-filter:blur(12px)}
textarea{width:100%;min-height:150px;border-radius:16px;border:1px solid rgba(255,255,255,.25);background:rgba(0,0,0,.35);color:#fff;padding:14px;font-family:ui-monospace,monospace;font-size:13px}
.actions{display:flex;flex-wrap:wrap;gap:12px;margin:14px 0}
.actions button{border:0;border-radius:999px;padding:12px 26px;font-weight:800;cursor:pointer;font-size:15px}
#btnDemo{background:linear-gradient(135deg,#e2725b,#f2b880);color:#1c1008}
#btnRun{background:rgba(255,255,255,.12);color:#fff;border:1px solid rgba(255,255,255,.35)}
h2.results{margin:30px 0 6px}
.note{color:#e8dccb;opacity:.8;line-height:1.5}
.items{margin-top:16px}
.card{background:linear-gradient(160deg,rgba(255,255,255,.11),rgba(255,255,255,.04));border:1px solid rgba(255,255,255,.17);border-radius:20px;padding:18px;backdrop-filter:blur(10px)}
.card h3{margin:0 0 6px;font-size:19px;overflow-wrap:anywhere}
.card .meta{color:#e8dccb;opacity:.85;font-size:14px;overflow-wrap:anywhere}
.card .val{font-size:40px;font-weight:800;color:#e2725b;margin:10px 0 2px}
.card .vlab{font-size:13px;text-transform:uppercase;letter-spacing:.08em;opacity:.75}
.card .cnote{margin-top:10px;color:#fff;opacity:.92}
footer{margin-top:36px;opacity:.7;font-size:14px;line-height:1.6}
.shelves{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:22px}
.shelves .card{border-bottom:10px solid #8a5a3b;border-radius:14px 14px 6px 6px}
.shelves .card::before{content:'';display:block;height:8px;border-radius:99px;background:linear-gradient(90deg,#e2725b,#f2b880);margin-bottom:14px}
@media(max-width:640px){.wrap{padding:18px 14px 36px}.hero,.panel{padding:18px}}
</style>
</head>
<body>
<div class="awning"></div>
<div class="wrap">
<header class="top">
<div class="brand"><span class="badge">ARA 1355</span><h1 data-i18n="title"></h1></div>
<nav class="langs" aria-label="Language">
<button type="button" data-lang="en">EN</button>
<button type="button" data-lang="pt">PT</button>
<button type="button" data-lang="es">ES</button>
</nav>
</header>
<p class="sub" data-i18n="subtitle"></p>
<section class="hero">
<h2 data-i18n="hero"></h2>
<div class="stall"><span></span><span></span><span></span></div><style>.stall{display:flex;gap:10px;margin-bottom:18px}.stall span{flex:1;height:14px;border-radius:99px;background:repeating-linear-gradient(90deg,#e2725b 0 34px,#f7e8d8 34px 68px)}</style>
<div class="metrics">
<div class="metric"><b id="m1">–</b><span data-i18n="metric1"></span></div>
<div class="metric"><b id="m2">–</b><span data-i18n="metric2"></span></div>
<div class="metric"><b id="m3">–</b><span data-i18n="metric3"></span></div>
</div>
</section>
<section class="panel">
<label for="input" data-i18n="input"></label>
<textarea id="input" spellcheck="false"></textarea>
<div class="actions">
<button type="button" id="btnDemo" data-i18n="demo"></button>
<button type="button" id="btnRun" data-i18n="run"></button>
</div>
<p class="note" data-i18n="note"></p>
</section>
<h2 class="results" data-i18n="results"></h2>
<p class="note" id="status" data-i18n="empty"></p>
<div class="items shelves" id="items"></div>
<footer data-i18n="footer"></footer>
</div>
<script>
var I18N={en:{"title":"Craft Curator","subtitle":"Selects and contextualizes craft collections for a showcase — scoring condition, rarity and story, with a diversity bonus so no technique or region monopolizes the shelf.","demo":"Load demo collection","run":"Curate selection","input":"Collection JSON (pieces with technique, region, year, condition, rarity, story)","results":"Curated showcase","empty":"Load the demo or paste a collection to curate.","metric1":"pieces selected","metric2":"average score","metric3":"techniques represented","value":"curation score","note":"Greedy selection: base score plus a bonus for each new technique, region and material. Everything runs locally; nothing leaves this machine.","footer":"ARA 1355 · Local and private · 127.0.0.1:13550 · A curation aid — it does not replace a curator, conservator or museum.","loading":"Curating…","error":"Could not curate that input","hero":"Fair showcase","note_a":"Shelf highlight — strong condition, rarity and story.","note_b":"Solid showcase piece with good context.","note_c":"Included for diversity; document its story further."},pt:{"title":"Curador de Artesanato","subtitle":"Seleciona e contextualiza acervos de artesanato para uma vitrine — pontuando conservação, raridade e história, com bônus de diversidade para nenhuma técnica ou região monopolizar a prateleira.","demo":"Carregar acervo de demonstração","run":"Curar seleção","input":"JSON do acervo (peças com técnica, região, ano, conservação, raridade, história)","results":"Vitrine curada","empty":"Carregue a demonstração ou cole um acervo para curar.","metric1":"peças selecionadas","metric2":"pontuação média","metric3":"técnicas representadas","value":"pontuação de curadoria","note":"Seleção gulosa: pontuação base mais bônus por técnica, região e material novos. Tudo roda localmente; nada sai desta máquina.","footer":"ARA 1355 · Local e privado · 127.0.0.1:13550 · Apoio à curadoria — não substitui curador, conservador ou museu.","loading":"Curando…","error":"Não foi possível curar essa entrada","hero":"Vitrine de feira","note_a":"Destaque da prateleira — conservação, raridade e história fortes.","note_b":"Peça sólida de vitrine, com bom contexto.","note_c":"Incluída pela diversidade; documente melhor sua história."},es:{"title":"Curador de Artesanía","subtitle":"Selecciona y contextualiza colecciones de artesanía para una vitrina — puntuando conservación, rareza e historia, con bono de diversidad para que ninguna técnica o región monopolice el estante.","demo":"Cargar colección de demostración","run":"Curar selección","input":"JSON de la colección (piezas con técnica, región, año, conservación, rareza, historia)","results":"Vitrina curada","empty":"Carga la demostración o pega una colección para curar.","metric1":"piezas seleccionadas","metric2":"puntuación media","metric3":"técnicas representadas","value":"puntuación de curaduría","note":"Selección voraz: puntuación base más bono por técnica, región y material nuevos. Todo corre localmente; nada sale de esta máquina.","footer":"ARA 1355 · Local y privado · 127.0.0.1:13550 · Apoyo a la curaduría — no sustituye a un curador, conservador o museo.","loading":"Curando…","error":"No se pudo curar esa entrada","hero":"Vitrina de feria","note_a":"Destacada del estante — conservación, rareza e historia fuertes.","note_b":"Pieza sólida de vitrina, con buen contexto.","note_c":"Incluida por diversidad; documenta mejor su historia."}};
var LANG='en';
function t(k){return I18N[LANG][k]||k;}
function esc(s){return String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');}
function applyLang(lang){
  LANG=I18N[lang]?lang:'en';
  document.documentElement.lang=LANG==='pt'?'pt-BR':LANG;
  document.title=t('title');
  var nodes=document.querySelectorAll('[data-i18n]');
  for(var i=0;i<nodes.length;i++){nodes[i].textContent=t(nodes[i].getAttribute('data-i18n'));}
  var btns=document.querySelectorAll('[data-lang]');
  for(var j=0;j<btns.length;j++){btns[j].className=btns[j].getAttribute('data-lang')===LANG?'on':'';}
  try{localStorage.setItem('ara1355-lang',LANG);}catch(e){}
  if(window.__last)render(window.__last);
}
function render(data){
  window.__last=data;
  document.getElementById('m1').textContent=data.metrics[0];
  document.getElementById('m2').textContent=data.metrics[1];
  document.getElementById('m3').textContent=data.metrics[2];
  document.getElementById('status').textContent='';
  var html='';
  for(var i=0;i<data.items.length;i++){
    var it=data.items[i];
    html+='<article class="card"><h3>'+esc(it.title)+'</h3><div class="meta">'+esc(it.meta)+'</div>'
      +'<div class="val">'+esc(it.value)+'</div><div class="vlab">'+esc(t('value'))+'</div>'
      +'<p class="cnote">'+esc(t(it.note))+'</p></article>';
  }
  document.getElementById('items').innerHTML=html;
}
function loadDemo(){
  document.getElementById('status').textContent=t('loading');
  fetch('/api/demo').then(function(r){return r.json();}).then(function(d){
    render(d);
    document.getElementById('input').value=JSON.stringify(d.input,null,2);
  }).catch(function(){document.getElementById('status').textContent=t('error');});
}
function run(){
  var payload;
  try{payload=JSON.parse(document.getElementById('input').value);}
  catch(e){document.getElementById('status').textContent=t('error');return;}
  document.getElementById('status').textContent=t('loading');
  fetch('/api/curate',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(payload)})
    .then(function(r){return r.json();}).then(function(d){
      if(d.error){document.getElementById('status').textContent=t('error')+': '+d.error;return;}
      render(d);
    }).catch(function(){document.getElementById('status').textContent=t('error');});
}
var btns=document.querySelectorAll('[data-lang]');
for(var i=0;i<btns.length;i++){(function(b){b.addEventListener('click',function(){applyLang(b.getAttribute('data-lang'));});})(btns[i]);}
document.getElementById('btnDemo').addEventListener('click',loadDemo);
document.getElementById('btnRun').addEventListener('click',run);
var saved=null;
try{saved=localStorage.getItem('ara1355-lang');}catch(e){}
applyLang(saved||'en');
loadDemo();
</script>
</body>
</html>
"##;

pub fn route(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGINA.to_string()),
        ("GET", "/api/health") => (200, "application/json",
            "{\"ok\":true,\"agente\":\"ara1355\",\"porta\":13550}".to_string()),
        ("GET", "/api/demo") => match demo() {
            Ok((curation, input)) => (200, "application/json", result_json(&curation, &input)),
            Err(e) => (500, "application/json", format!("{{\"error\":\"{}\"}}", escape(&e))),
        },
        ("POST", "/api/curate") => {
            let parsed = parse(body).and_then(|input| {
                let (limit, pieces) = parse_input(&input)?;
                Ok(result_json(&curate(limit, &pieces), &input))
            });
            match parsed {
                Ok(json) => (200, "application/json", json),
                Err(e) => (400, "application/json", format!("{{\"error\":\"{}\"}}", escape(&e))),
            }
        }
        _ => (404, "application/json", "{\"error\":\"not found\"}".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", crate::PORTA))?;
    println!("ARA 1355 — Craft Curator at http://127.0.0.1:{}", crate::PORTA);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let _ = handle(&mut s);
        }
    }
    Ok(())
}

fn handle(stream: &mut std::net::TcpStream) -> std::io::Result<()> {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 8192];
    let mut header_end = None;
    let mut content_length = 0usize;
    loop {
        let n = stream.read(&mut chunk)?;
        if n == 0 { break; }
        buf.extend_from_slice(&chunk[..n]);
        if header_end.is_none() {
            if let Some(pos) = find_subslice(&buf, b"\r\n\r\n") {
                header_end = Some(pos + 4);
                let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                for line in head.lines() {
                    if let Some(v) = line.strip_prefix("content-length:") {
                        content_length = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(end) = header_end {
            if buf.len() >= end + content_length { break; }
        }
        if buf.len() > 1_048_576 { break; }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut parts = text.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or("");
    let body = parts.next().unwrap_or("");
    let mut line = head.lines().next().unwrap_or("").split_whitespace();
    let method = line.next().unwrap_or("GET");
    let path = line.next().unwrap_or("/").split('?').next().unwrap_or("/");
    let (status, ctype, payload) = route(method, path, body);
    let reason = match status { 200 => "OK", 400 => "Bad Request", 404 => "Not Found", _ => "Error" };
    let response = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
        payload.len());
    stream.write_all(response.as_bytes())?;
    stream.flush()
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}
