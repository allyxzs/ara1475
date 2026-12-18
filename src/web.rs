//! Trilingual page for ARA 1475 (EN default, PT, ES) — dense star ball UI.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1475 — Globular Cluster Explorer</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 85% -10%,rgba(252,211,77,.22),transparent),radial-gradient(760px 520px at -10% 110%,rgba(146,64,14,.35),transparent),#0a0803;color:#fef9e7}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(252,211,77,.28);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#fde68a;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#fcd34d,#f59e0b);color:#451a03}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#e8d9ae;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(252,211,77,.22);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.hero{display:grid;grid-template-columns:minmax(280px,520px) 1fr;gap:22px;align-items:center}
@media(max-width:820px){.hero{grid-template-columns:1fr}}
canvas{width:100%;max-width:520px;aspect-ratio:1;display:block;margin:auto}
.big{font-size:clamp(34px,4.5vw,52px);font-weight:800;color:#fcd34d;line-height:1.05}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px;margin-top:14px}
.stat{border-radius:20px;padding:14px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12)}
.stat span{display:block;color:#d6c48f;font-size:13px;text-transform:uppercase;letter-spacing:.06em}
.stat b{font-size:26px;display:block;margin-top:4px;overflow-wrap:anywhere}
.badge{display:inline-block;border-radius:999px;padding:5px 12px;background:rgba(252,211,77,.18);border:1px solid #fcd34d;color:#fde68a;font-weight:700;font-size:13px}
.row{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.05);margin-top:10px;cursor:pointer;border:1px solid transparent}
.row.sel{border-color:#fcd34d;background:rgba(252,211,77,.10)}
.controls{display:flex;flex-wrap:wrap;gap:12px;align-items:center;margin-top:12px}
select{background:#171106;color:#fef3c7;border:1px solid rgba(252,211,77,.4);border-radius:999px;padding:9px 14px;font-weight:700}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(252,211,77,.3);background:#120d04;color:#fef9e7;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#fcd34d,#f59e0b);color:#451a03;cursor:pointer;margin-top:12px}
.note{color:#cbb87e;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1475</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><div class="hero">
<div><canvas id="ball" width="640" height="640"></canvas><p class="note" data-i18n="ballhint"></p></div>
<div><span class="badge" id="badge"></span><div class="big" id="cname">–</div>
<p class="sub" id="cmeta"></p><div class="grid" id="stats"></div></div>
</div></section>
<section class="card"><h2 data-i18n="ranking"></h2>
<div class="controls"><span data-i18n="sortby"></span>
<nav class="pill" id="sorts">
<button data-sort="distance" data-i18n="sort_distance"></button>
<button data-sort="mass" data-i18n="sort_mass"></button>
<button data-sort="density" data-i18n="sort_density"></button>
<button data-sort="escape" data-i18n="sort_escape"></button></nav>
<label><span data-i18n="maxdist"></span>
<select id="maxdist"><option value="0" data-i18n="all"></option><option value="15">15 kly</option><option value="25">25 kly</option><option value="40">40 kly</option></select></label>
</div><div id="rows"></div><p class="note" id="summary"></p></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="explore_btn"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{
title:"Globular Cluster Explorer",
subtitle:"A dense ball of ancient stars on your desk: real globular clusters with distance, mass, density and escape velocity estimates — private and offline.",
ballhint:"The star ball redraws with the Shapley–Sawyer concentration of the selected cluster: class I packs the core, class XII spreads it out.",
distance:"Distance",
mass:"Mass",
density:"Mean density",
escape:"Escape velocity",
diameter:"Linear diameter",
magnitude:"Magnitude",
constellation:"Constellation",
concentration:"Concentration",
halflight:"Half-light radius",
age:"Age",
highconc:"Highly concentrated core",
ranking:"Cluster ranking",
sortby:"Sort by",
sort_distance:"Distance",
sort_mass:"Mass",
sort_density:"Density",
sort_escape:"Escape",
maxdist:"Max distance",
all:"All",
nearest:"Nearest",
mostmassive:"Most massive",
densest:"Densest",
meanage:"Mean age",
clusters:"clusters",
try:"Explore your own clusters",
tryhint:"Paste JSON like the example with a clusters list and explore locally. Concentration accepts a roman class I–XII or a number.",
explore_btn:"Explore",
limits:"Honest limits: catalog values are approximate published figures and the density and escape velocity are simplified estimates from mass and half-light radius, not dynamical models. For research, use current catalogs and literature.",
ok:"Exploration updated.",
err:"Invalid JSON or cluster values.",
kly:"kly",
pc:"pc",
gyr:"Gyr",
class:"class"
},
pt:{
title:"Explorador de Aglomerados Globulares",
subtitle:"Uma bola densa de estrelas antigas na sua mesa: aglomerados globulares reais com distância, massa, densidade e estimativas de velocidade de escape — privado e offline.",
ballhint:"A bola de estrelas é redesenhada com a concentração Shapley–Sawyer do aglomerado selecionado: a classe I aperta o núcleo, a classe XII espalha.",
distance:"Distância",
mass:"Massa",
density:"Densidade média",
escape:"Velocidade de escape",
diameter:"Diâmetro linear",
magnitude:"Magnitude",
constellation:"Constelação",
concentration:"Concentração",
halflight:"Raio de meia-luz",
age:"Idade",
highconc:"Núcleo muito concentrado",
ranking:"Ranking de aglomerados",
sortby:"Ordenar por",
sort_distance:"Distância",
sort_mass:"Massa",
sort_density:"Densidade",
sort_escape:"Escape",
maxdist:"Distância máxima",
all:"Todas",
nearest:"Mais próximo",
mostmassive:"Mais massivo",
densest:"Mais denso",
meanage:"Idade média",
clusters:"aglomerados",
try:"Explore seus próprios aglomerados",
tryhint:"Cole JSON como o exemplo, com uma lista clusters, e explore localmente. A concentração aceita classe romana I–XII ou número.",
explore_btn:"Explorar",
limits:"Limites honestos: os valores de catálogo são números publicados aproximados e a densidade e a velocidade de escape são estimativas simplificadas a partir da massa e do raio de meia-luz, não modelos dinâmicos. Para pesquisa, use catálogos e literatura atuais.",
ok:"Exploração atualizada.",
err:"JSON ou valores de aglomerado inválidos.",
kly:"mil anos-luz",
pc:"pc",
gyr:"Gyr",
class:"classe"
},
es:{
title:"Explorador de Cúmulos Globulares",
subtitle:"Una bola densa de estrellas antiguas en tu escritorio: cúmulos globulares reales con distancia, masa, densidad y estimaciones de velocidad de escape — privado y sin conexión.",
ballhint:"La bola de estrellas se redibuja con la concentración Shapley–Sawyer del cúmulo seleccionado: la clase I aprieta el núcleo, la clase XII lo dispersa.",
distance:"Distancia",
mass:"Masa",
density:"Densidad media",
escape:"Velocidad de escape",
diameter:"Diámetro lineal",
magnitude:"Magnitud",
constellation:"Constelación",
concentration:"Concentración",
halflight:"Radio de semiluz",
age:"Edad",
highconc:"Núcleo muy concentrado",
ranking:"Ranking de cúmulos",
sortby:"Ordenar por",
sort_distance:"Distancia",
sort_mass:"Masa",
sort_density:"Densidad",
sort_escape:"Escape",
maxdist:"Distancia máxima",
all:"Todas",
nearest:"Más cercano",
mostmassive:"Más masivo",
densest:"Más denso",
meanage:"Edad media",
clusters:"cúmulos",
try:"Explora tus propios cúmulos",
tryhint:"Pega JSON como el ejemplo, con una lista clusters, y explora localmente. La concentración acepta clase romana I–XII o un número.",
explore_btn:"Explorar",
limits:"Límites honestos: los valores de catálogo son cifras publicadas aproximadas y la densidad y la velocidad de escape son estimaciones simplificadas a partir de la masa y el radio de semiluz, no modelos dinámicos. Para investigar, usa catálogos y literatura actuales.",
ok:"Exploración actualizada.",
err:"JSON o valores de cúmulo no válidos.",
kly:"miles de años luz",
pc:"pc",
gyr:"Gyr",
class:"clase"
}};
let lang=localStorage.getItem("ara1475-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0,sort="distance",maxdist=0,spin=0;
function esc(s){return String(s).replace(/[&<>"]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));}
function view(){if(!data)return[];
 let rows=data.ranking.filter(r=>!maxdist||r.distance_kly<=maxdist);
 const key={distance:"distance_kly",mass:"mass_msun",density:"mean_density",escape:"escape_kms"}[sort];
 rows.sort((a,b)=>sort==="distance"?a[key]-b[key]:b[key]-a[key]); return rows;}
function rng(seed){return function(){seed|=0;seed=seed+0x6D2B79F5|0;let t=Math.imul(seed^seed>>>15,1|seed);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296;};}
function drawBall(c){const cv=document.getElementById("ball"),x=cv.getContext("2d");
 const W=cv.width,H=cv.height,cx=W/2,cy=H/2,R=W*0.46;
 x.clearRect(0,0,W,H);
 const g=x.createRadialGradient(cx,cy,0,cx,cy,R);
 g.addColorStop(0,"rgba(252,211,77,.38)");g.addColorStop(.55,"rgba(245,158,11,.14)");g.addColorStop(1,"rgba(245,158,11,0)");
 x.fillStyle=g;x.beginPath();x.arc(cx,cy,R,0,7);x.fill();
 const exp=2.4-(c.concentration_class-1)*(1.7/11),rand=rng(1475+c.concentration_class*97);
 for(let i=0;i<1500;i++){const r=R*Math.pow(rand(),exp),a=rand()*6.283+spin*(1.2-r/R);
  const px=cx+r*Math.cos(a),py=cy+r*Math.sin(a)*0.96,s=rand();
  const rad=s>0.97?2.6:s>0.85?1.8:1.1;
  x.fillStyle=s>0.9?"rgba(255,255,255,.95)":s>0.55?"rgba(253,230,138,.9)":"rgba(252,211,77,.65)";
  x.beginPath();x.arc(px,py,rad,0,7);x.fill();}
 x.strokeStyle="rgba(252,211,77,.35)";x.setLineDash([4,7]);
 x.beginPath();x.arc(cx,cy,R*0.55,0,7);x.stroke();x.setLineDash([]);}
function fmtMass(m){return m>=1e6?(m/1e6).toFixed(2)+" M☉×10⁶":Math.round(m/1000)+"k M☉";}
function render(){const t=I18N[lang],rows=view(); if(sel>=rows.length)sel=0;
 const c=rows[sel]; if(!c)return;
 document.getElementById("cname").textContent=c.name;
 document.getElementById("badge").textContent=t.concentration+" "+t.class+" "+c.concentration+(c.high_concentration?" · "+t.highconc:"");
 document.getElementById("cmeta").textContent=t.constellation+": "+c.constellation+" · "+t.magnitude+" "+c.magnitude.toFixed(1)+" · "+t.age+" "+c.age_gyr.toFixed(1)+" "+t.gyr;
 const stats=[[t.distance,c.distance_kly.toFixed(1)+" "+t.kly],[t.mass,fmtMass(c.mass_msun)],
  [t.density,Math.round(c.mean_density).toLocaleString()+" M☉/"+t.pc+"³"],
  [t.escape,c.escape_kms.toFixed(1)+" km/s"],[t.diameter,c.linear_diameter_pc.toFixed(1)+" "+t.pc],
  [t.halflight,c.half_light_pc.toFixed(2)+" "+t.pc]];
 document.getElementById("stats").innerHTML=stats.map(s=>'<div class="stat"><span>'+esc(s[0])+'</span><b>'+esc(s[1])+'</b></div>').join("");
 document.getElementById("rows").innerHTML=rows.map((r,i)=>'<div class="row'+(i===sel?" sel":"")+'" data-i="'+i+'"><strong>'+esc(r.name)+'</strong><span>'+r.distance_kly.toFixed(1)+" "+t.kly+" · "+fmtMass(r.mass_msun)+" · "+t.class+" "+r.concentration+" · "+r.escape_kms.toFixed(1)+' km/s</span></div>').join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});
 document.getElementById("summary").textContent=data.count+" "+t.clusters+" · "+t.nearest+": "+data.nearest+" · "+t.mostmassive+": "+data.most_massive+" · "+t.densest+": "+data.densest+" · "+t.meanage+" "+data.mean_age_gyr.toFixed(1)+" "+t.gyr;
 document.querySelectorAll("[data-sort]").forEach(b=>b.classList.toggle("on",b.dataset.sort===sort));
 drawBall(c);}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1475-lang",lang);apply();});
document.querySelectorAll("[data-sort]").forEach(b=>b.onclick=()=>{sort=b.dataset.sort;sel=0;render();});
document.getElementById("maxdist").onchange=e=>{maxdist=+e.target.value;sel=0;render();};
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/explore",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({clusters:[{name:"Omega Centauri",constellation:"Centaurus",distance_kly:15.8,magnitude:3.7,diameter_arcmin:36.3,concentration:"VIII",half_light_pc:7.0,mass_msun:4000000,age_gyr:12.0}]},null,2);
apply();
setInterval(()=>{spin+=0.004;const rows=view();if(rows[sel])drawBall(rows[sel]);},90);
</script></body></html>
"##;
