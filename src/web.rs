//! Trilingual web page: orbital hub ring hero, live search/filter and the
//! 99-agent card grid. English default; EN/PT/ES selector saves preference.

pub const I18N_EN: &[(&str, &str)] = &[
    ("title", "Central Space Hub"),
    ("sub", "The 99 agents of family 14xx - Space, Sky & Frontiers"),
    ("search", "Search by number, name or function..."),
    ("all", "All languages"),
    ("agents", "agents"),
    ("showing", "showing"),
    ("port", "port"),
    ("open", "Open repository"),
    ("loading", "Loading catalog..."),
    ("none", "No agent matches this search."),
    ("note", "Agent names and functions are shown as registered in the family plan; the interface itself is fully trilingual."),
    ("family", "Family 14xx"),
];
pub const I18N_PT: &[(&str, &str)] = &[
    ("title", "Central do Espaço"),
    ("sub", "Os 99 agentes da família 14xx - Espaço, Céu & Fronteiras"),
    ("search", "Busque por número, nome ou função..."),
    ("all", "Todas as linguagens"),
    ("agents", "agentes"),
    ("showing", "mostrando"),
    ("port", "porta"),
    ("open", "Abrir repositório"),
    ("loading", "Carregando catálogo..."),
    ("none", "Nenhum agente corresponde a esta busca."),
    ("note", "Nomes e funções dos agentes aparecem como registrados no plano da família; a interface em si é totalmente trilíngue."),
    ("family", "Família 14xx"),
];
pub const I18N_ES: &[(&str, &str)] = &[
    ("title", "Central del Espacio"),
    ("sub", "Los 99 agentes de la familia 14xx - Espacio, Cielo y Fronteras"),
    ("search", "Busca por número, nombre o función..."),
    ("all", "Todos los lenguajes"),
    ("agents", "agentes"),
    ("showing", "mostrando"),
    ("port", "puerto"),
    ("open", "Abrir repositorio"),
    ("loading", "Cargando catálogo..."),
    ("none", "Ningún agente coincide con esta búsqueda."),
    ("note", "Los nombres y funciones de los agentes se muestran como están registrados en el plan de la familia; la interfaz es totalmente trilingüe."),
    ("family", "Familia 14xx"),
];

fn dict_json(dict: &[(&str, &str)]) -> String {
    let items: Vec<String> = dict
        .iter()
        .map(|(k, v)| format!("\"{}\":\"{}\"", k, crate::catalogo::json_escape(v)))
        .collect();
    format!("{{{}}}", items.join(","))
}

pub fn pagina_html() -> String {
    let i18n = format!(
        "{{\"en\":{},\"pt\":{},\"es\":{}}}",
        dict_json(I18N_EN),
        dict_json(I18N_PT),
        dict_json(I18N_ES)
    );
    PAGE.replace("__I18N__", &i18n)
}

const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 1499 Central Space Hub</title>
<style>
:root{--acc:#7dd3fc;--bg:#04121f;--panel:rgba(8,38,60,.72);--line:#155e86;--txt:#f0f9ff;--mut:#a8c8dc}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(1000px 560px at 85% -10%,#0b3a5c,var(--bg));color:var(--txt)}
.wrap{max-width:1220px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
h1{margin:0;font-size:clamp(28px,5vw,46px)}.sub{color:var(--mut);margin-top:4px}
.langs{display:flex;gap:8px}.langs button{border:1px solid var(--acc);background:transparent;color:var(--txt);border-radius:999px;padding:8px 16px;cursor:pointer;font-weight:700}
.langs button.on{background:var(--acc);color:#082f49}
.hero{display:grid;grid-template-columns:repeat(auto-fit,minmax(320px,1fr));gap:18px;margin-top:20px}
.card{background:var(--panel);border:1px solid var(--line);border-radius:24px;padding:20px;backdrop-filter:blur(8px)}
.big{font-size:64px;font-weight:800;color:var(--acc);line-height:1}
input[type=search]{width:100%;padding:14px 18px;border-radius:999px;border:1px solid var(--line);background:#06263d;color:var(--txt);font-size:16px}
.pills{display:flex;flex-wrap:wrap;gap:8px;margin:14px 0}.pills button{border-radius:999px;border:1px solid var(--line);background:#082f49;color:var(--txt);padding:8px 15px;cursor:pointer}
.pills button.on{background:var(--acc);color:#082f49;font-weight:700}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(250px,1fr));gap:14px;margin-top:16px}
.agent{background:var(--panel);border:1px solid var(--line);border-radius:20px;padding:16px}
.agent .num{font-size:30px;font-weight:800;color:var(--acc)}
.agent h3{margin:4px 0}.agent p{color:var(--mut);margin:4px 0 10px;min-height:40px}
.tag{display:inline-block;border:1px solid var(--line);border-radius:999px;padding:2px 10px;margin-right:6px;font-size:13px;color:var(--mut)}
.agent a{color:var(--acc);font-weight:700;text-decoration:none}
.mut{color:var(--mut)}.disc{color:var(--mut);font-size:13px;margin-top:18px}
.stats{display:flex;flex-wrap:wrap;gap:24px;margin-top:10px}
</style></head><body><div class="wrap">
<header><div><h1 data-i="title"></h1><div class="sub" data-i="sub"></div></div>
<nav class="langs" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="hero">
<section class="card">
<svg id="ring" viewBox="0 0 420 340" width="100%" role="img" aria-label="Orbital hub ring"></svg>
</section>
<section class="card">
<div class="mut" data-i="family"></div>
<div class="stats">
<div><div class="big" id="total">99</div><div class="mut" data-i="agents"></div></div>
<div><div class="big" id="shown" style="font-size:44px">-</div><div class="mut" data-i="showing"></div></div>
</div>
<div id="byLang" class="pills"></div>
<input type="search" id="q">
<div class="pills" id="langPills"></div>
</section>
</div>
<main class="grid" id="grid"></main>
<p class="disc" data-i="note"></p></div>
<script>
const I18N=__I18N__;
let lang=localStorage.getItem("ara1499-lang")||"en"; if(!I18N[lang])lang="en";
let agents=[],filterLang="";
const $=id=>document.getElementById(id);
function t(k){return I18N[lang][k]||k}
function applyLang(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i]").forEach(e=>e.textContent=t(e.dataset.i));
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 $("q").placeholder=t("search");renderPills();render();}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1499-lang",lang);applyLang()});
function drawRing(){const cx=210,cy=170,r=140;let s='<circle cx="'+cx+'" cy="'+cy+'" r="'+r+'" fill="none" stroke="#7dd3fc" stroke-width="2" opacity=".55"/>';
 s+='<circle cx="'+cx+'" cy="'+cy+'" r="72" fill="none" stroke="#e0f2fe" stroke-width="1.5" opacity=".4"/>';
 const cols={Go:"#7dd3fc",TypeScript:"#a78bfa",Python:"#4ade80",Rust:"#fb923c"};
 agents.forEach((a,i)=>{const ang=2*Math.PI*i/Math.max(agents.length,1)-Math.PI/2;
  const x=cx+r*Math.cos(ang),y=cy+r*Math.sin(ang);
  s+='<a href="'+a.url+'"><circle cx="'+x.toFixed(1)+'" cy="'+y.toFixed(1)+'" r="5" fill="'+cols[a.lang]+'"><title>ara'+a.n+" "+a.name+"</title></circle></a>";});
 s+='<circle cx="'+cx+'" cy="'+cy+'" r="34" fill="#f0f9ff"/><text x="'+cx+'" y="'+(cy+8)+'" text-anchor="middle" font-size="24" font-weight="bold" fill="#082f49">99</text>';
 $("ring").innerHTML=s;}
function renderPills(){const langs=["","Go","TypeScript","Python","Rust"];
 $("langPills").innerHTML=langs.map(l=>'<button data-fl="'+l+'" class="'+(filterLang===l?"on":"")+'">'+(l||t("all"))+"</button>").join("");
 document.querySelectorAll("[data-fl]").forEach(b=>b.onclick=()=>{filterLang=b.dataset.fl;renderPills();render()});}
function render(){const q=$("q").value.trim().toLowerCase();
 const list=agents.filter(a=>(!filterLang||a.lang===filterLang)&&
   (!q||String(a.n).includes(q)||a.name.toLowerCase().includes(q)||a.function.toLowerCase().includes(q)));
 $("shown").textContent=list.length;
 $("grid").innerHTML=list.length?list.map(a=>'<article class="agent"><div class="num">ara'+a.n+"</div><h3>"+a.name+"</h3><p>"+a.function+'</p><span class="tag">'+a.lang+'</span><span class="tag">'+t("port")+" "+a.port+'</span><br><br><a href="'+a.url+'">'+t("open")+" ↗</a></article>").join("")
  :'<p class="mut">'+t("none")+"</p>";}
$("q").addEventListener("input",render);
fetch("/api/catalog").then(r=>r.json()).then(d=>{agents=d.agents;$("total").textContent=d.count;
 const counts={};agents.forEach(a=>counts[a.lang]=(counts[a.lang]||0)+1);
 $("byLang").innerHTML=Object.entries(counts).map(([l,c])=>'<button disabled>'+l+" · "+c+"</button>").join("");
 drawRing();applyLang();});
applyLang();
</script></body></html>"##;
