//! `PREFIX.html`: the result page, built only from `PREFIX.json` and its report part
//! (`PREFIX.report.json`). One self-contained file (fonts embedded), German and English to switch,
//! light and dark, print with page numbers.
use serde_json::{Value, json};

use crate::report::{DOI, OTHER_KIV, REPO, SMALL_ISOFORM};

const FONT400: &[u8] = include_bytes!("fonts/plex-mono-400.woff2");
const FONT500: &[u8] = include_bytes!("fonts/plex-mono-500.woff2");

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn b64(d: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(d.len() / 3 * 4 + 4);
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            o.push(if i <= c.len() { A[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    o
}

const CSS: &str = r#"
:root{--bg:#FAF9F5;--surface:#FFFFFF;--fg:#141413;--mut:#3F3E38;--soft-fg:#6E6C63;--line:#D8D5C7;--hair:rgba(216,213,199,.78);--acc:#D97757;--acc-t:#B34D30;--ok:#248A3D;--okdot:#34C759;--warn:#B34D30;--soft:#F2F0E8;--f1:#C2410C;--f2:#9A7400;--f3:#4D7C0F;--f4:#0E7490;--shadow:0 1px 2px rgba(20,20,19,.04),0 10px 28px rgba(20,20,19,.055);--r:14px;--ease:cubic-bezier(.22,.61,.36,1)}
@media (prefers-color-scheme:dark){:root{--bg:#1C1C1E;--surface:#2C2C2E;--fg:#FFFFFF;--mut:rgba(235,235,245,.72);--soft-fg:rgba(235,235,245,.55);--line:#38383A;--hair:rgba(255,255,255,.1);--acc-t:#E38B69;--ok:#30D158;--okdot:#30D158;--warn:#E38B69;--soft:#242426;--f1:#FB8A5C;--f2:#E3B341;--f3:#9BCB5A;--f4:#4FC3D9;--shadow:0 1px 2px rgba(0,0,0,.28),0 12px 30px rgba(0,0,0,.3)}}
@font-face{font-family:'IBM Plex Mono';font-weight:400;font-style:normal;font-display:swap;src:url(data:font/woff2;base64,F400) format('woff2')}
@font-face{font-family:'IBM Plex Mono';font-weight:500;font-style:normal;font-display:swap;src:url(data:font/woff2;base64,F500) format('woff2')}
*{box-sizing:border-box}
html{-webkit-text-size-adjust:100%}
body{margin:0;background:var(--bg);color:var(--fg);font:400 14px/1.6 'IBM Plex Mono',ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;-webkit-font-smoothing:antialiased}
.bar{position:sticky;top:0;z-index:5;background:color-mix(in srgb,var(--bg) 82%,transparent);-webkit-backdrop-filter:saturate(180%) blur(18px);backdrop-filter:saturate(180%) blur(18px);border-bottom:1px solid var(--hair)}
.bar-in{max-width:1000px;margin:0 auto;padding:12px 24px;display:flex;align-items:center;justify-content:space-between;gap:16px}
.brand{font-weight:500;letter-spacing:.02em;font-size:13px}.brand i{font-style:normal;color:var(--acc-t)}
.seg{display:inline-flex;background:var(--soft);border:1px solid var(--hair);border-radius:999px;padding:3px;gap:2px}
.seg button{font:inherit;font-size:12px;font-weight:500;background:none;border:0;border-radius:999px;color:var(--soft-fg);padding:5px 14px;cursor:pointer;transition:background 140ms var(--ease),color 140ms var(--ease)}
.seg button:hover{color:var(--fg)}
body[data-lang=de] nav.lang button[data-set=de],body[data-lang=en] nav.lang button[data-set=en],body[data-tab=r] nav.tabs button[data-tab=r],body[data-tab=d] nav.tabs button[data-tab=d]{background:var(--surface);color:var(--fg);box-shadow:0 1px 2px rgba(20,20,19,.12)}
main{max-width:1000px;margin:0 auto;padding:40px 24px 64px}
body[data-lang=de] main.l-en,body[data-lang=en] main.l-de{display:none}
body[data-tab=r] section.tab-d,body[data-tab=d] section.tab-r{display:none}
.eyebrow{font-size:12px;font-weight:500;letter-spacing:.1em;text-transform:uppercase;color:var(--acc-t);margin-bottom:8px}
h1{font-size:30px;line-height:1.2;font-weight:500;margin:0;letter-spacing:-.01em}
h2{font-size:12px;font-weight:500;letter-spacing:.1em;text-transform:uppercase;color:var(--soft-fg);margin:40px 0 12px}
nav.tabs{margin:28px 0 4px}
.ruo{font-size:11px;font-weight:500;letter-spacing:.06em;text-transform:uppercase;color:var(--acc-t);border:1px solid color-mix(in srgb,var(--acc) 40%,transparent);border-radius:999px;display:inline-block;padding:3px 12px;margin:0 0 22px}
.head{display:grid;grid-template-columns:repeat(4,1fr);gap:0;margin-top:22px;background:var(--surface);border:1px solid var(--hair);border-radius:var(--r);box-shadow:var(--shadow);overflow:hidden}
.head div{padding:12px 16px;border-right:1px solid var(--hair);border-bottom:1px solid var(--hair);min-width:0}.head div:nth-child(4n){border-right:0}.head div:nth-last-child(-n+4){border-bottom:0}
.head span{display:block;font-size:11px;letter-spacing:.06em;text-transform:uppercase;color:var(--soft-fg)}.head b{display:block;font-weight:500;font-size:13px;margin-top:3px;overflow-wrap:anywhere}
.cards{display:grid;grid-template-columns:repeat(4,1fr);gap:14px;margin-top:28px}
.card{background:var(--surface);border:1px solid var(--hair);border-radius:var(--r);padding:18px 18px 16px;box-shadow:var(--shadow)}
.card b{display:block;font-size:26px;line-height:1.15;font-weight:500;letter-spacing:-.01em}
.card span{display:block;margin-top:6px;color:var(--soft-fg);font-size:12px;line-height:1.4}
.card.w b{color:var(--warn)}
.panel{background:var(--surface);border:1px solid var(--hair);border-radius:var(--r);box-shadow:var(--shadow);padding:6px 20px;overflow-x:auto}
.panel.fig{padding:16px 20px 10px}
table{width:100%;border-collapse:collapse}
th{font-weight:500;text-align:left;color:var(--soft-fg);font-size:11px;letter-spacing:.06em;text-transform:uppercase;border-bottom:1px solid var(--line);padding:12px 12px 10px 0}
td{border-bottom:1px solid var(--hair);padding:11px 12px 11px 0;vertical-align:top}
tr:last-child td{border-bottom:0}
td.g{font-weight:500;white-space:nowrap}
td.n{text-align:right;white-space:nowrap}
tr.absent td{color:var(--soft-fg)}tr.absent td.g{font-weight:400}
.copies{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(19em,100%),1fr));gap:6px 28px}
.full{display:block;color:var(--soft-fg);font-size:12px}
.nm{white-space:nowrap;font-weight:500;letter-spacing:.01em}.nm .gn{color:var(--soft-fg);font-weight:400}
.fd{-webkit-print-color-adjust:exact;print-color-adjust:exact}
.fd.k1{color:var(--f1)}.fd.k2{color:var(--f2)}.fd.k3{color:var(--f3)}
.fd.off{color:var(--soft-fg);font-weight:400}
.note{color:var(--soft-fg);font-size:12px;line-height:1.55}
.warn{color:var(--warn)}
.ok{color:var(--ok)}
a{color:var(--acc-t);text-decoration:none}a:hover{text-decoration:underline}
.alert{margin:22px 0 0;padding:12px 16px;border-radius:var(--r);background:color-mix(in srgb,var(--acc) 12%,var(--surface));border:1px solid color-mix(in srgb,var(--acc) 40%,transparent);font-size:12px;line-height:1.55}
.kv{color:var(--mut);font-size:12px;margin:10px 0}
.kv b{color:var(--fg);font-weight:500}
ul.find{list-style:none;padding:0;margin:0}ul.find li{padding:10px 0;border-bottom:1px solid var(--hair);font-size:13px}ul.find li:last-child{border-bottom:0}
.lv{display:inline-block;width:8px;height:8px;border-radius:50%;margin-right:10px;border:1px solid var(--okdot);vertical-align:1px;-webkit-print-color-adjust:exact;print-color-adjust:exact}.lv.certain{background:var(--okdot)}.lv.partial{background:linear-gradient(90deg,var(--okdot) 50%,transparent 50%)}.lv.none{border-color:var(--line)}
details{background:var(--surface);border:1px solid var(--hair);border-radius:var(--r);margin:0 0 10px;padding:0 20px;box-shadow:0 1px 2px rgba(20,20,19,.04);transition:box-shadow 220ms var(--ease)}
details[open]{box-shadow:var(--shadow);padding-bottom:12px}
summary{cursor:pointer;list-style:none;padding:14px 0;display:flex;align-items:baseline;gap:12px;flex-wrap:wrap}summary::-webkit-details-marker{display:none}
summary:after{content:'';margin-left:auto;width:7px;height:7px;border-right:1.5px solid var(--soft-fg);border-bottom:1.5px solid var(--soft-fg);transform:rotate(-45deg);transition:transform 220ms var(--ease);align-self:center}
details[open] summary:after{transform:rotate(45deg)}
summary b{font-weight:500;min-width:6em}summary .c{color:var(--soft-fg);font-size:12px}
h4.ah{font-size:12px;font-weight:500;letter-spacing:.1em;text-transform:uppercase;color:var(--acc-t);margin:18px 0 2px;padding-top:12px;border-top:1px solid var(--hair)}details h4.ah:first-of-type{border-top:0;padding-top:0}
.legend{background:var(--surface);border:1px solid var(--hair);border-radius:var(--r);box-shadow:var(--shadow);padding:16px 20px 6px;margin:0 0 14px;overflow-x:auto}.legend .note{margin:2px 0 10px}.legend h3{font-size:12px;font-weight:500;letter-spacing:.06em;text-transform:uppercase;color:var(--soft-fg);margin:0 0 6px}
.alist{font-size:12px;color:var(--mut);margin:4px 0 10px;overflow-wrap:anywhere}.alist b{color:var(--fg);font-weight:500}
svg{-webkit-print-color-adjust:exact;print-color-adjust:exact;display:block;max-width:100%;height:auto;overflow:visible}
svg text{font-family:'IBM Plex Mono',ui-monospace,monospace}
@media (max-width:720px){.panel svg:not(.fdia){min-width:640px;max-width:none}}
svg.fdia{margin:6px 0 10px}
svg.fdia .fn{font:500 18px 'IBM Plex Mono',ui-monospace,monospace;fill:var(--fg)}svg.fdia .fg{fill:var(--soft-fg);font-weight:400}
svg.fdia .br,svg.fdia .ln{fill:none!important;stroke-width:1.6;stroke-linejoin:round;stroke-linecap:round}
svg.fdia .k1{stroke:var(--f1);fill:var(--f1)}svg.fdia .k2{stroke:var(--f2);fill:var(--f2)}svg.fdia .k3{stroke:var(--f3);fill:var(--f3)}
svg.fdia tspan.fk1{fill:var(--f1)}svg.fdia tspan.fk2{fill:var(--f2)}svg.fdia tspan.fk3{fill:var(--f3)}svg.fdia tspan.off{fill:var(--soft-fg);font-weight:400}
svg.fdia .br.off,svg.fdia .ln.off{stroke:var(--line);stroke-dasharray:3 3}svg.fdia circle.off{fill:var(--line);stroke:none}svg.fdia circle{stroke:none}
svg.fdia .lb{font:400 12px 'IBM Plex Mono',ui-monospace,monospace;fill:var(--mut)}svg.fdia .lb.off{fill:var(--soft-fg)}
svg .ax{font-size:11px;fill:var(--soft-fg)}svg .axt{font-size:11px;fill:var(--soft-fg);letter-spacing:.06em}
svg .grid{stroke:var(--line);stroke-width:1}svg .band{fill:var(--soft)}
svg .dot.ok{fill:var(--okdot)}svg .dot.bad{fill:var(--warn)}svg .dot.zero{fill:var(--surface);stroke:var(--soft-fg);stroke-width:1.4}
svg .vl{font-size:11px;fill:var(--mut);font-weight:500}svg .vl.bad{fill:var(--warn)}
svg .gb{stroke-width:1.4}svg .gb.a{fill:color-mix(in srgb,var(--f4) 16%,var(--surface));stroke:var(--f4)}svg .gb.b{fill:color-mix(in srgb,var(--acc) 18%,var(--surface));stroke:var(--acc)}svg .gb.no{fill:none;stroke:var(--line);stroke-dasharray:4 3}
svg .gt{font-size:11px;font-weight:500;fill:var(--fg)}svg .gt.no{fill:var(--soft-fg);font-weight:400}svg .gc{font-size:11px;fill:var(--mut)}svg .gc.bad{fill:var(--warn);font-weight:500}
svg .sep{stroke:var(--soft-fg);stroke-dasharray:2 3}svg .fw{stroke:var(--fg);stroke-width:2}
svg .rb.r-gene{fill:var(--soft-fg)}svg .rb.r-3{fill:var(--f1)}svg .rb.r-5{fill:var(--f2)}svg .rb.r-7{fill:var(--f3)}
.keys{display:flex;flex-wrap:wrap;gap:6px 18px;font-size:11px;color:var(--soft-fg);margin:6px 0 4px}.keys i{display:inline-block;width:12px;height:12px;border-radius:3px;vertical-align:-2px;margin-right:6px;border:1.4px solid;-webkit-print-color-adjust:exact;print-color-adjust:exact}
.keys i.a{background:color-mix(in srgb,var(--f4) 16%,var(--surface));border-color:var(--f4)}.keys i.b{background:color-mix(in srgb,var(--acc) 18%,var(--surface));border-color:var(--acc)}.keys i.no{border-color:var(--line);border-style:dashed}.keys i.fw{border:0;border-top:2px solid var(--fg);border-radius:0;height:6px}
.keys i.ok{background:var(--okdot);border-color:var(--okdot);border-radius:50%}.keys i.bad{background:var(--warn);border-color:var(--warn);border-radius:50%}.keys i.band{background:var(--soft);border-color:var(--line)}
.prose{padding:8px 20px}.prose p,.prose li{margin:10px 0;color:var(--mut);font-size:13px;line-height:1.65}.prose ul{padding-left:18px}
.tip{cursor:help;text-decoration:underline dotted color-mix(in srgb,var(--soft-fg) 70%,transparent);text-underline-offset:3px;text-decoration-thickness:1px;outline:none}.tip:focus-visible{outline:2px solid var(--acc);outline-offset:2px;border-radius:3px}
#tt{position:fixed;z-index:50;max-width:min(420px,calc(100vw - 24px));background:var(--fg);color:var(--bg);font:400 11.5px/1.55 'IBM Plex Mono',ui-monospace,monospace;letter-spacing:0;text-transform:none;white-space:pre-line;padding:10px 12px;border-radius:10px;box-shadow:0 8px 28px rgba(20,20,19,.22);pointer-events:none;opacity:0;transform:translateY(2px);transition:opacity 120ms var(--ease),transform 120ms var(--ease)}#tt.on{opacity:1;transform:none}
footer{margin-top:48px;border-top:1px solid var(--line);padding-top:18px;color:var(--soft-fg);font-size:12px}
footer p{margin:6px 0}
@page{size:A4;margin:16mm 14mm 18mm;@bottom-right{content:counter(page) ' / ' counter(pages);font:400 9px 'IBM Plex Mono',monospace;color:#6E6C63}@bottom-left{content:'lpa-wgs · RUO';font:400 9px 'IBM Plex Mono',monospace;color:#6E6C63}}
@media print{.bar,nav.tabs{display:none}summary:after{display:none}#tt{display:none}.tip{text-decoration:none}:root{--bg:#fff;--surface:#fff;--fg:#141413;--mut:#3F3E38;--soft-fg:#6E6C63;--line:#D8D5C7;--hair:rgba(216,213,199,.78);--acc-t:#B34D30;--ok:#248A3D;--okdot:#34C759;--warn:#B34D30;--soft:#F2F0E8;--f1:#C2410C;--f2:#9A7400;--f3:#4D7C0F;--f4:#0E7490;--shadow:none}main{padding:0;max-width:none}a{color:inherit}tr,summary,.kv,svg{break-inside:avoid}h2,h4{break-after:avoid}body{font-size:11px}.card,.panel,details,.legend{box-shadow:none}.head{grid-template-columns:repeat(4,1fr)}}
@media (max-width:720px){.cards{grid-template-columns:repeat(2,1fr)}h1{font-size:24px}.panel,details{padding-left:14px;padding-right:14px}#tt{max-width:calc(100vw - 16px)}.head{grid-template-columns:repeat(2,1fr)}.head div:nth-child(4n){border-right:1px solid var(--hair)}.head div:nth-child(2n){border-right:0}.head div:nth-last-child(-n+4){border-bottom:1px solid var(--hair)}.head div:nth-last-child(-n+2){border-bottom:0}}
"#;

const JS: &str = r#"
function aria(){document.querySelectorAll('nav.lang button').forEach(b=>b.setAttribute('aria-pressed',b.dataset.set===document.body.dataset.lang));document.querySelectorAll('nav.tabs button').forEach(b=>b.setAttribute('aria-pressed',b.dataset.tab===document.body.dataset.tab))}
function setL(l){document.body.dataset.lang=l;document.documentElement.lang=l;aria();try{localStorage.setItem('lpa-wgs-lang',l)}catch(e){}}
try{const s=localStorage.getItem('lpa-wgs-lang');if(s==='de'||s==='en')setL(s)}catch(e){}
document.querySelectorAll('nav.lang button').forEach(b=>b.addEventListener('click',()=>setL(b.dataset.set)));
document.querySelectorAll('nav.tabs button').forEach(b=>b.addEventListener('click',()=>{document.body.dataset.tab=b.dataset.tab;aria();scrollTo(0,0)}));
const tt=document.createElement('div');tt.id='tt';tt.setAttribute('role','tooltip');document.body.appendChild(tt);let cur=null;
function showT(el){cur=el;tt.textContent=el.dataset.tip;tt.classList.add('on');const r=el.getBoundingClientRect(),w=tt.offsetWidth,h=tt.offsetHeight;let x=Math.min(Math.max(8,r.left),innerWidth-w-8),y=r.bottom+8;if(y+h>innerHeight-8)y=Math.max(8,r.top-h-8);tt.style.left=x+'px';tt.style.top=y+'px'}
function hideT(){cur=null;tt.classList.remove('on')}
document.addEventListener('pointerover',e=>{if(e.pointerType!=='mouse')return;const el=e.target.closest('[data-tip]');if(el&&el!==cur)showT(el);else if(!el&&cur)hideT()});
document.addEventListener('focusin',e=>{const el=e.target.closest('[data-tip]');if(el)showT(el)});document.addEventListener('focusout',hideT);
document.addEventListener('click',e=>{const el=e.target.closest('[data-tip]');if(el&&el.tagName!=='A')showT(el);else if(!el)hideT()});
addEventListener('scroll',hideT,{passive:true});addEventListener('keydown',e=>{if(e.key==='Escape')hideT()});
aria();
addEventListener('beforeprint',()=>document.querySelectorAll('details').forEach(d=>d.open=true));
"#;

fn val(v: &Value) -> String {
    match v {
        Value::Null => "-".into(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => if *b { "✓".into() } else { "✗".into() },
        x => x.to_string(),
    }
}

/// a label with an explanation shown on hover, focus or tap
fn tip(text: &str, explain: &str) -> String {
    format!("<span class=\"tip\" tabindex=\"0\" data-tip=\"{}\">{text}</span>", esc(explain))
}

/// x position of a copy number on a scale from 0 to `max`
fn sx(v: f64, max: f64, l: f64, w: f64) -> f64 {
    l + v.clamp(0.0, max) / max * w
}

/// the KIV-2 copies of this sample: both chromosomes together with the 95 % interval on one scale,
/// and, when the reads split them, the two alleles on a second scale with the range of small isoforms
fn kiv2_plot(rep: &Value, de: bool) -> String {
    let t = |d: &'static str, e: &'static str| if de { d } else { e };
    let k = &rep["kiv2"];
    let (cn, lo, hi) = (k["kiv2"].as_f64().unwrap_or(0.0), k["low"].as_f64().unwrap_or(0.0), k["high"].as_f64().unwrap_or(0.0));
    let al = &rep["kiv2_alleles"];
    let split = al.is_object();
    let (w, l, pw) = (860.0, 150.0, 680.0);
    let h = if split { 190.0 } else { 100.0 };
    let max_t = ((hi.max(60.0) / 10.0).ceil() * 10.0).max(60.0);
    let mut s = format!("<svg viewBox=\"0 0 {w} {h}\" width=\"{w}\" role=\"img\" aria-label=\"{}\">", t("KIV-2-Kopien dieser Probe", "KIV-2 copies of this sample"));
    // scale 1: both chromosomes
    let y = 40.0;
    s.push_str(&format!("<text class=\"axt\" x=\"0\" y=\"{}\">{}</text>", y + 4.0, t("BEIDE ZUSAMMEN", "BOTH TOGETHER")));
    let mut v = 0.0;
    while v <= max_t + 0.1 {
        let x = sx(v, max_t, l, pw);
        s.push_str(&format!("<line class=\"grid\" x1=\"{x:.1}\" y1=\"{}\" x2=\"{x:.1}\" y2=\"{}\"/><text class=\"ax\" x=\"{x:.1}\" y=\"{}\" text-anchor=\"middle\">{v:.0}</text>", y - 14.0, y + 14.0, y + 30.0));
        v += 10.0;
    }
    let (x0, x1, xc) = (sx(lo, max_t, l, pw), sx(hi, max_t, l, pw), sx(cn, max_t, l, pw));
    s.push_str(&format!("<rect class=\"band\" x=\"{x0:.1}\" y=\"{}\" width=\"{:.1}\" height=\"16\" rx=\"3\"/>", y - 8.0, (x1 - x0).max(1.0)));
    s.push_str(&format!("<circle class=\"dot ok\" cx=\"{xc:.1}\" cy=\"{y}\" r=\"6\"/><text class=\"vl\" x=\"{xc:.1}\" y=\"{}\" text-anchor=\"middle\">{cn:.1}</text>", y - 18.0));
    if split {
        let (a, b) = (al["smaller"].as_f64().unwrap_or(0.0), al["larger"].as_f64().unwrap_or(0.0));
        let max_a = ((b.max(40.0) / 10.0).ceil() * 10.0).max(40.0);
        let y = 130.0;
        s.push_str(&format!("<text class=\"axt\" x=\"0\" y=\"{}\">{}</text>", y + 4.0, t("JE CHROMOSOM", "PER CHROMOSOME")));
        let xs = sx(SMALL_ISOFORM - OTHER_KIV, max_a, l, pw);
        s.push_str(&format!("<rect class=\"small\" x=\"{l}\" y=\"{}\" width=\"{:.1}\" height=\"28\"/>", y - 14.0, xs - l));
        let mut v = 0.0;
        while v <= max_a + 0.1 {
            let x = sx(v, max_a, l, pw);
            s.push_str(&format!("<line class=\"grid\" x1=\"{x:.1}\" y1=\"{}\" x2=\"{x:.1}\" y2=\"{}\"/><text class=\"ax\" x=\"{x:.1}\" y=\"{}\" text-anchor=\"middle\">{v:.0}</text>", y - 14.0, y + 14.0, y + 30.0));
            v += 5.0;
        }
        for (val, cls) in [(a, "s"), (b, "g")] {
            let x = sx(val, max_a, l, pw);
            s.push_str(&format!("<circle class=\"dot al {cls}\" cx=\"{x:.1}\" cy=\"{y}\" r=\"6\"/><text class=\"vl\" x=\"{x:.1}\" y=\"{}\" text-anchor=\"middle\">{val:.1}</text>", y - 18.0));
        }
    }
    s.push_str(&format!("<text class=\"axt\" x=\"{:.1}\" y=\"{}\" text-anchor=\"middle\">{}</text></svg>", l + pw / 2.0, h - 2.0, t("KIV-2-KOPIEN", "KIV-2 COPIES")));
    s
}

fn one(rep: &Value, part: &Value, de: bool) -> String {
    let m = part["messages"][if de { "de" } else { "en" }].as_str().unwrap_or("").to_string();
    let r = |t: &Value| esc(&crate::report::resolve(&m, t));
    let k = |key: &str| r(&json!({"key": key}));
    let t = |d: &'static str, e: &'static str| if de { d } else { e };
    let empty = vec![];
    let list = |v: &Value| v.as_array().unwrap_or(&empty).clone();
    let h = &part["head"];
    let kv = &rep["kiv2"];
    let al = &rep["kiv2_alleles"];
    let vars = list(&rep["variants"]);
    let mut o = String::new();

    let sample = h["sample"].as_str().unwrap_or("");
    o.push_str(&format!("<div class=\"ruo\">{}</div>\n<div class=\"eyebrow\">{}</div><h1>{}</h1>\n", r(&h["notice"]), t("LPA aus dem Genom", "LPA from the genome"), esc(sample)));
    let inputs: Vec<String> = list(&h["inputs"]).iter().map(|x| esc(x["name"].as_str().unwrap_or(""))).collect();
    let in_tip: Vec<String> = list(&h["inputs"]).iter().map(|x| format!("{} · {} bytes · crc32 {} ({})", x["name"].as_str().unwrap_or(""), val(&x["bytes"]), val(&x["crc32"]), val(&x["crc32_scope"]))).collect();
    let crc = h["result"]["crc32"].as_str().unwrap_or("").to_uppercase();
    let qok = part["quality"]["ok"].as_bool();
    let cells = [
        (tip(t("Probe", "Sample"), t("Name der Probe, aus dem Namen der Ausgabedateien.", "Name of the sample, from the name of the output files.")), esc(sample)),
        (tip(t("Berichtsnummer", "Report number"), t("Prüfsumme (CRC32) der Ergebnisdatei: gleiches Ergebnis, gleiche Nummer; jede Änderung gibt eine andere.", "Checksum (CRC32) of the result file: same result, same number; any change gives another.")), format!("LPA-{}", esc(&crc))),
        (tip(t("Eingabe", "Input"), &if in_tip.is_empty() { "-".to_string() } else { in_tip.join("\n") }), if inputs.is_empty() { "-".into() } else { inputs.join(", ") }),
        (tip(t("Laufzeit", "Run time"), t("Dauer des Laufs von der Eingabe bis zum Ergebnis.", "Time of the run from input to result.")), h["runtime_s"].as_f64().map(|s| format!("{s:.1} s")).unwrap_or("-".into())),
        (tip(t("Software", "Software"), &format!("lpa-wgs {} · commit {}", val(&rep["version"]), val(&h["commit"]))), format!("lpa-wgs {}", esc(&val(&rep["version"])))),
        (tip(t("Referenz", "Reference"), t("Im Programm eingebautes Fenster von GRCh38 um das LPA-Gen (chr6:160 450 000-160 700 000); GRCh37-Eingaben werden umgerechnet.", "Window of GRCh38 around the LPA gene built into the program (chr6:160,450,000-160,700,000); GRCh37 input is converted.")), "GRCh38 LPA".to_string()),
        (
            tip(t("Tiefe", "Depth"), t("Mittlere Zählung (k-mer-Tiefe) der 31-mere aus dem Einzelkopie-Teil von LPA; diese Tiefe gilt als zwei Kopien. Eine k-mer-Tiefe ist kleiner als die Basentiefe.", "Mean count (k-mer depth) of the 31-mers from the single-copy part of LPA; this depth counts as two copies. A k-mer depth is lower than the base depth.")),
            format!("{:.1}", kv["norm_depth"].as_f64().unwrap_or(0.0)),
        ),
        (
            tip(t("Qualität", "Quality"), t("Bestanden, wenn alle Prüfungen der Tabelle „Qualität des Laufs“ erfüllt sind; sonst eingeschränkt.", "Passed when all checks of the table “Run quality” are met; otherwise limited.")),
            match qok {
                Some(true) => format!("<span class=\"ok\">{}</span>", t("bestanden", "passed")),
                Some(false) => format!("<span class=\"warn\">{}</span>", t("eingeschränkt", "limited")),
                None => "-".into(),
            },
        ),
    ];
    o.push_str("<div class=\"head\">");
    for (a, b) in cells {
        o.push_str(&format!("<div><span>{a}</span><b>{b}</b></div>"));
    }
    o.push_str("</div>\n");

    // cards
    let card = |w: bool, big: String, label: String| format!("<div class=\"card{}\"><b>{big}</b><span>{label}</span></div>", if w { " w" } else { "" });
    let carried: Vec<String> = vars.iter().filter(|v| v["alt_alleles"].as_u64().unwrap_or(0) > 0).map(|v| val(&v["id"])).collect();
    let unsure = vars.iter().filter(|v| !matches!(v["call"].as_str(), Some("0/0" | "0/1" | "1/1"))).count();
    let small = al.is_object() && al["smaller"].as_f64().unwrap_or(99.0) + OTHER_KIV <= SMALL_ISOFORM;
    o.push_str("<div class=\"cards\">");
    o.push_str(&card(false, format!("{:.1}", kv["kiv2"].as_f64().unwrap_or(0.0)), tip(t("KIV-2-Kopien, beide Chromosomen", "KIV-2 copies, both chromosomes"), t("Summe der KIV-2-Wiederholungen beider LPA-Allele. Weniger Kopien gehen meist mit kleineren Apolipoprotein(a)-Isoformen und höherem Lp(a) einher.", "Sum of the KIV-2 repeats of both LPA alleles. Fewer copies mostly go with smaller apolipoprotein(a) isoforms and higher Lp(a)."))));
    o.push_str(&card(false, format!("{:.1}–{:.1}", kv["low"].as_f64().unwrap_or(0.0), kv["high"].as_f64().unwrap_or(0.0)), tip(t("95-%-Intervall", "95 % interval"), t("Aus der Schwankung der Tiefe zwischen 10-kb-Blöcken des LPA-Gens.", "From the depth variation between 10 kb blocks of the LPA gene."))));
    o.push_str(&card(
        small,
        if al.is_object() { format!("{:.0} / {:.0}", al["smaller"].as_f64().unwrap_or(0.0), al["larger"].as_f64().unwrap_or(0.0)) } else { "–".into() },
        tip(
            t("KIV-2 je Chromosom", "KIV-2 per chromosome"),
            t("Kleineres und größeres Allel, wenn die Reads zwei Allele trennen (etwa die Hälfte der Genome); sonst „–“. Orange: das kleinere Allel liegt im Bereich kleiner Isoformen.", "Smaller and larger allele when the reads separate two alleles (about half of the genomes); otherwise “–”. Orange: the smaller allele lies in the range of small isoforms."),
        ),
    ));
    o.push_str(&card(
        unsure > 0,
        format!("{} / {}", carried.len(), vars.len()),
        tip(t("Varianten getragen", "variants carried"), &format!("{}{}", t("Lp(a)-Varianten mit mindestens einer Kopie: ", "Lp(a) variants with at least one copy: "), if carried.is_empty() { "-".to_string() } else { carried.join(", ") })),
    ));
    o.push_str("</div>\n");
    for l in list(&part["limits"]).iter().filter(|l| l["sample"] == true) {
        o.push_str(&format!("<div class=\"alert\">{}</div>\n", r(&l["text"])));
    }

    // key findings
    o.push_str(&format!("<h2>{}</h2>\n<div class=\"panel\"><ul class=\"find\">\n", k("sec-findings")));
    for f in list(&part["findings"]) {
        let lv = f["certainty"]["level"].as_str().unwrap_or("none");
        o.push_str(&format!("<li><span class=\"lv {lv}\"></span>{}</li>\n", r(&f["text"])));
    }
    o.push_str("</ul></div>\n");

    // figure
    o.push_str(&format!("<h2>{}</h2>\n<div class=\"panel fig\">{}", k("chart-kiv2"), kiv2_plot(rep, de)));
    let mut keys = format!("<span><i class=\"ok\"></i>{}</span><span><i class=\"band\"></i>{}</span>", t("Schätzung", "estimate"), t("95-%-Intervall", "95 % interval"));
    if al.is_object() {
        keys.push_str(&format!("<span><i class=\"als\"></i>{}</span><span><i class=\"alg\"></i>{}</span><span><i class=\"small\"></i>{}</span>", t("kleineres Allel", "smaller allele"), t("größeres Allel", "larger allele"), t("kleine Isoform (höchstens 22 Kringel IV)", "small isoform (at most 22 kringle IV)")));
    }
    o.push_str(&format!(
        "<div class=\"keys\">{keys}</div><p class=\"note\">{}</p></div>\n",
        t(
            "Eine Isoform von Apolipoprotein(a) hat neben den KIV-2-Wiederholungen neun weitere Kringel IV (KIV-1, KIV-3 bis KIV-10). Kleine Isoformen gehen meist mit hohem Lp(a) einher; der Wert im Blut hängt aber auch von weiteren Varianten ab.",
            "Besides the KIV-2 repeats an apolipoprotein(a) isoform has nine further kringle IV (KIV-1, KIV-3 to KIV-10). Small isoforms mostly go with high Lp(a); the blood level also depends on further variants."
        )
    ));

    // tables of the report part
    for x in list(&part["results"]).iter().filter(|x| x["kind"] == "table") {
        o.push_str(&format!("<h2>{}</h2>\n<div class=\"panel\"><table><thead><tr>", r(&x["title"])));
        for c in list(&x["columns"]) {
            o.push_str(&format!("<th>{}</th>", r(&c)));
        }
        o.push_str("</tr></thead><tbody>");
        for row in list(&x["rows"]) {
            o.push_str("<tr>");
            for (i, c) in list(&row).iter().enumerate() {
                let txt = if c.is_object() { r(c) } else { esc(&val(c)) };
                o.push_str(&format!("<td class=\"{}\">{txt}</td>", if i == 0 { "g" } else if c.is_number() { "n" } else { "" }));
            }
            o.push_str("</tr>");
        }
        o.push_str("</tbody></table></div>\n");
    }

    // quality
    o.push_str(&format!("<h2>{}</h2>\n<div class=\"panel\"><table>", k("sec-quality")));
    for q in list(&part["quality"]["items"]) {
        let mark = match q["ok"].as_bool() {
            Some(true) => "<span class=\"ok\">✓</span>",
            Some(false) => "<span class=\"warn\">!</span>",
            None => "",
        };
        o.push_str(&format!("<tr><td style=\"width:2em\">{mark}</td><td>{}</td><td class=\"n\">{}</td><td class=\"note\">{}</td></tr>", r(&q["label"]), esc(&val(&q["value"])), r(&q["requirement"])));
    }
    o.push_str("</table></div>\n");

    // method, validation, limits, references
    o.push_str(&format!("<h2>{}</h2>\n<div class=\"panel prose\"><p>{}</p><p>{}</p></div>\n", k("sec-method"), r(&part["method"]["text"]), r(&part["method"]["paper"]["text"])));
    o.push_str(&format!("<h2>{}</h2>\n<div class=\"panel prose\"><ul>", k("sec-validation")));
    for v in list(&part["validation"]) {
        o.push_str(&format!("<li>{}</li>", r(&v["text"])));
    }
    o.push_str(&format!("</ul></div>\n<h2>{}</h2>\n<div class=\"panel prose\"><ul>", k("sec-limits")));
    for l in list(&part["limits"]) {
        o.push_str(&format!("<li>{}</li>", r(&l["text"])));
    }
    o.push_str(&format!("</ul></div>\n<h2>{}</h2>\n<div class=\"panel prose\"><ul>", k("sec-references")));
    for x in list(&part["references"]) {
        let link = x["doi"].as_str().map(|d| format!("https://doi.org/{d}")).unwrap_or_else(|| x["url"].as_str().unwrap_or("").to_string());
        o.push_str(&format!("<li>{}{}</li>", esc(x["apa"].as_str().unwrap_or("")), if link.is_empty() { String::new() } else { format!(" <a href=\"{}\">{}</a>", esc(&link), esc(&link)) }));
    }
    o.push_str("</ul></div>\n");
    let cite = if DOI.is_empty() { format!("<a href=\"{REPO}\">{REPO}</a>") } else { format!("DOI <a href=\"https://doi.org/{DOI}\">{DOI}</a>") };
    o.push_str(&format!(
        "<footer><p>lpa-wgs {} · {} · {} {} · crc32 {}</p></footer>\n",
        esc(&val(&rep["version"])),
        cite,
        t("Ergebnisdatei", "Result file"),
        esc(&val(&h["result"]["file"])),
        esc(&val(&h["result"]["crc32"]))
    ));
    o
}

/// the page from the result and its report part; first language from `LPA_WGS_LANG` (de/en) or `LANG`
pub fn render(rep: &Value, part: &Value) -> String {
    let lang = std::env::var("LPA_WGS_LANG").or_else(|_| std::env::var("LANG")).unwrap_or_default().to_ascii_lowercase();
    let first = if lang.starts_with("de") { "de" } else { "en" };
    let css = CSS.replace("F400", &b64(FONT400)).replace("F500", &b64(FONT500)) + EXTRA_CSS;
    let sample = esc(part["head"]["sample"].as_str().unwrap_or(""));
    let crc = esc(&part["head"]["result"]["crc32"].as_str().unwrap_or("").to_uppercase());
    let mut o = format!(
        "<!DOCTYPE html>\n<html lang=\"{first}\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n<title>lpa-wgs · {sample}</title>\n<style>{css}\n@page{{@bottom-left{{content:'{sample} · LPA-{crc} · lpa-wgs · RUO'}}}}</style></head><body data-lang=\"{first}\" data-tab=\"r\">\n<header class=\"bar\"><div class=\"bar-in\"><div class=\"brand\">PJ Labs <i>·</i> lpa-wgs</div><nav class=\"seg lang\"><button type=\"button\" data-set=\"de\">Deutsch</button><button type=\"button\" data-set=\"en\">English</button></nav></div></header>\n"
    );
    o.push_str(&format!("<main lang=\"de\" class=\"l-de\">\n{}</main>\n<main lang=\"en\" class=\"l-en\">\n{}</main>\n", one(rep, part, true), one(rep, part, false)));
    o.push_str("<script>");
    o.push_str(JS);
    o.push_str("</script></body></html>\n");
    o
}

const EXTRA_CSS: &str = "
svg .small{fill:color-mix(in srgb,var(--acc) 14%,transparent)}svg .dot.al.s{fill:var(--acc)}svg .dot.al.g{fill:var(--f4)}
.keys i.als{background:var(--acc);border-color:var(--acc);border-radius:50%}.keys i.alg{background:var(--f4);border-color:var(--f4);border-radius:50%}.keys i.small{background:color-mix(in srgb,var(--acc) 14%,transparent);border-color:transparent}
";

/// write PREFIX.html (and PREFIX.report.json, which it is built from) from PREFIX.json
pub fn write(prefix: &str) -> Result<(), String> {
    let (_, rep) = crate::report::load(prefix)?;
    crate::report::write(prefix)?;
    let part: Value = serde_json::from_str(&std::fs::read_to_string(format!("{prefix}.report.json")).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let out = format!("{prefix}.html");
    std::fs::write(&out, render(&rep, &part)).map_err(|e| format!("{out}: {e}"))
}

/// `lpa-wgs html PREFIX.json`: the page again, e.g. after an update of the program
pub fn run(a: &[String]) {
    let Some(j) = a.first() else { crate::errors::fail("LW-E001", "usage: lpa-wgs html PREFIX.json") };
    let prefix = j.strip_suffix(".json").unwrap_or(j);
    if !std::path::Path::new(&format!("{prefix}.json")).is_file() {
        crate::errors::fail("LW-E021", &format!("{prefix}.json not found"));
    }
    write(prefix).unwrap_or_else(|e| if e.contains(".json") { crate::errors::fail("LW-E021", &e) } else { crate::errors::fail("LW-E020", &e) });
    eprintln!("[html] wrote {prefix}.html");
}

#[cfg(test)]
mod tests {
    /// the page shows the numbers of the result in both languages, and no message stays unresolved
    #[test]
    fn page_from_result() {
        let rep = serde_json::json!({"schema": "genome.lpa.v1", "tool": "lpa-wgs", "version": "9.9.9", "sample": "S2", "input": "x", "read_pairs": 1000,
            "kiv2": {"kiv2": 24.6, "low": 22.9, "high": 26.3, "norm_depth": 30.0, "kiv2_depth": 369.0, "block_cv": 0.03},
            "kiv2_alleles": {"smaller": 10.2, "larger": 14.4, "support": 60},
            "variants": [{"id": "rs10455872", "pos_grch38": 160589086, "refb": "A", "alt": "G", "ref_depth": 14.0, "alt_depth": 15.0, "call": "0/1", "alt_alleles": 1, "quality": 99.0, "effect": "raises Lp(a) (Clarke 2009)"}],
            "seconds": 1.0});
        let dir = std::env::temp_dir().join(format!("lpa-wgs-html-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("S2");
        let p = p.to_str().unwrap();
        std::fs::write(format!("{p}.json"), rep.to_string()).unwrap();
        super::write(p).unwrap();
        let h = std::fs::read_to_string(format!("{p}.html")).unwrap();
        for want in ["24.6", "22.9–26.3", "10 / 14", "rs10455872", "einmal vorhanden (0/1)", "present once (0/1)", "kleine Isoform", "lang=\"de\"", "lang=\"en\""] {
            assert!(h.contains(want), "{want} missing");
        }
        assert!(!h.contains("[kiv") && !h.contains("[call") && !h.contains("{ $"), "unresolved message");
        assert_eq!(h.matches("<svg").count(), 2, "one figure per language");
        std::fs::remove_dir_all(&dir).ok();
    }
}
