//! `PREFIX.html`: the result page, built only from `PREFIX.json` and its report part
//! (`PREFIX.report.json`). One self-contained file (fonts embedded), German and English to switch,
//! light and dark, print with page numbers.
use serde_json::{Value, json};

use crate::report::{DOI, OTHER_KIV, REPO, SMALL_ISOFORM};

/// Author ORCID, as in CITATION.cff and the software report.
pub const ORCID: &str = "0009-0001-3351-1179";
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
:root{--bg:#FAF9F5;--surface:#FFFFFF;--fg:#141413;--mut:#3F3E38;--soft-fg:#6E6C63;--line:#D8D5C7;--hair:rgba(216,213,199,.78);--acc:#a88600;--acc-t:#7A5A16;--ok:#248A3D;--okdot:#34C759;--warn:#8a6e00;--soft:#F2F0E8;--f1:#C2410C;--f2:#9A7400;--f3:#4D7C0F;--f4:#0E7490;--shadow:0 1px 2px rgba(20,20,19,.04),0 10px 28px rgba(20,20,19,.055);--r:14px;--ease:cubic-bezier(.22,.61,.36,1)}
@media (prefers-color-scheme:dark){:root{--bg:#1B1A19;--surface:#201F1E;--fg:#ECEBE6;--mut:#BCB9B0;--soft-fg:#A8A59C;--line:#383736;--hair:#383736;--acc-t:#D4AE5C;--ok:#30D158;--okdot:#30D158;--warn:#E38B69;--soft:#262524;--f1:#FB8A5C;--f2:#E3B341;--f3:#9BCB5A;--f4:#4FC3D9;--shadow:0 1px 2px rgba(0,0,0,.28),0 12px 30px rgba(0,0,0,.3)}}
@font-face{font-family:'IBM Plex Mono';font-weight:400;font-style:normal;font-display:swap;src:url(data:font/woff2;base64,F400) format('woff2')}
@font-face{font-family:'IBM Plex Mono';font-weight:500;font-style:normal;font-display:swap;src:url(data:font/woff2;base64,F500) format('woff2')}
*{box-sizing:border-box}
html{-webkit-text-size-adjust:100%}
body{margin:0;background:var(--bg);color:var(--fg);font:400 14px/1.6 'IBM Plex Mono',ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;-webkit-font-smoothing:antialiased}
.bar{position:sticky;top:0;z-index:5;background:color-mix(in srgb,var(--bg) 82%,transparent);-webkit-backdrop-filter:saturate(180%) blur(18px);backdrop-filter:saturate(180%) blur(18px);border-bottom:1px solid var(--hair)}
.bar-in{max-width:1000px;margin:0 auto;padding:12px 24px;display:flex;align-items:center;justify-content:space-between;gap:16px}
.brand{font-weight:500;letter-spacing:.02em;font-size:13px}.brand i{font-style:normal;color:var(--acc-t)}
.seg{display:inline-flex;background:var(--soft);border:1px solid var(--hair);border-radius:999px;padding:3px;gap:2px}
.seg button,.seg label{font:inherit;font-size:12px;font-weight:500;background:none;border:0;border-radius:999px;color:var(--soft-fg);padding:5px 14px;cursor:pointer;transition:background 140ms var(--ease),color 140ms var(--ease)}
.seg button:hover,.seg label:hover{color:var(--fg)}
body:has(#L-de:checked) nav.lang label[for=L-de],body:has(#L-en:checked) nav.lang label[for=L-en],body:has(#T-r:checked) nav.tabs label[for=T-r],body:has(#T-d:checked) nav.tabs label[for=T-d]{background:var(--surface);color:var(--fg);box-shadow:0 1px 2px rgba(20,20,19,.12)}
main{max-width:1000px;margin:0 auto;padding:40px 24px 64px}
input.sw{position:absolute;opacity:0;width:1px;height:1px;pointer-events:none}body:has(#L-de:checked) main.l-en,body:has(#L-en:checked) main.l-de{display:none}
body:has(#T-r:checked) section.tab-d,body:has(#T-d:checked) section.tab-r{display:none}body:has(input.sw:focus-visible) .seg{outline:2px solid var(--acc);outline-offset:2px}
.eyebrow{font-size:12px;font-weight:500;letter-spacing:.1em;text-transform:uppercase;color:var(--acc-t);margin-bottom:8px}
h1{font-size:30px;line-height:1.2;font-weight:500;margin:0;letter-spacing:-.01em}
h2{font-size:12px;font-weight:500;letter-spacing:.1em;text-transform:uppercase;color:var(--soft-fg);margin:40px 0 12px}
nav.tabs{margin:28px 0 4px}
.ruo{font-size:11px;font-weight:500;letter-spacing:.06em;text-transform:uppercase;color:var(--acc-t);border:1px solid color-mix(in srgb,var(--acc) 40%,transparent);border-radius:14px;display:inline-block;line-height:1.5;padding:4px 14px;margin:0 0 22px}
.head{display:grid;grid-template-columns:repeat(4,1fr);gap:1px;margin-top:22px;background:var(--hair);border:1px solid var(--hair);border-radius:var(--r);box-shadow:var(--shadow);overflow:hidden}
.head div{padding:12px 16px;background:var(--surface);min-width:0}.head div.w2{grid-column:span 2}
.head span{display:block;font-size:11px;letter-spacing:.06em;text-transform:uppercase;color:var(--soft-fg)}.head b{display:block;font-weight:500;font-size:13px;margin-top:3px;overflow-wrap:anywhere}.head b span.nw{display:inline-block;max-width:100%;box-sizing:border-box;padding-left:2ch;text-indent:-2ch;font-size:inherit;letter-spacing:normal;text-transform:none;color:inherit;margin:0}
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
td.n,th.n{text-align:right;white-space:nowrap}.panel+.panel{margin-top:12px}th:last-child,td:last-child{padding-right:0}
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
@media print{.bar,nav.tabs{display:none}section.tab-r,section.tab-d{display:block!important}section.tab-d{break-before:page}summary:after{display:none}#tt{display:none}.tip{text-decoration:none}:root{--bg:#fff;--surface:#fff;--fg:#141413;--mut:#3F3E38;--soft-fg:#6E6C63;--line:#D8D5C7;--hair:rgba(216,213,199,.78);--acc-t:#7A5A16;--ok:#248A3D;--okdot:#34C759;--warn:#8a6e00;--soft:#F2F0E8;--f1:#C2410C;--f2:#9A7400;--f3:#4D7C0F;--f4:#0E7490;--shadow:none}main{padding:0;max-width:none}a{color:inherit}tr,summary,.kv,svg{break-inside:avoid}h2,h4{break-after:avoid}body{font-size:11px}.card,.panel,details,.legend{box-shadow:none}.head{grid-template-columns:repeat(4,1fr)}}
@media (max-width:720px){.cards{grid-template-columns:repeat(2,1fr)}h1{font-size:24px}.panel,details{padding-left:14px;padding-right:14px}#tt{max-width:calc(100vw - 16px)}.head{grid-template-columns:repeat(2,1fr)}}
"#;

const JS: &str = r#"
// the switches work without JavaScript (radio fields and CSS); the script only remembers the language
const L=document.getElementById('L-de'),E=document.getElementById('L-en');
try{const s=localStorage.getItem('lpa-wgs-lang');if(s==='de')L.checked=true;if(s==='en')E.checked=true}catch(e){}
function lang(){const l=L.checked?'de':'en';document.documentElement.lang=l;try{localStorage.setItem('lpa-wgs-lang',l)}catch(e){}}
[L,E].forEach(x=>x.addEventListener('change',lang));lang();
document.querySelectorAll('#T-r,#T-d').forEach(x=>x.addEventListener('change',()=>scrollTo(0,0)));
const tt=document.createElement('div');tt.id='tt';tt.setAttribute('role','tooltip');document.body.appendChild(tt);let cur=null;
function showT(el){cur=el;tt.textContent=el.dataset.tip;tt.classList.add('on');const r=el.getBoundingClientRect(),w=tt.offsetWidth,h=tt.offsetHeight;let x=Math.min(Math.max(8,r.left),innerWidth-w-8),y=r.bottom+8;if(y+h>innerHeight-8)y=Math.max(8,r.top-h-8);tt.style.left=x+'px';tt.style.top=y+'px'}
function hideT(){cur=null;tt.classList.remove('on')}
document.addEventListener('pointerover',e=>{if(e.pointerType!=='mouse')return;const el=e.target.closest('[data-tip]');if(el&&el!==cur)showT(el);else if(!el&&cur)hideT()});
document.addEventListener('focusin',e=>{const el=e.target.closest('[data-tip]');if(el)showT(el)});document.addEventListener('focusout',hideT);
document.addEventListener('click',e=>{const el=e.target.closest('[data-tip]');if(el&&el.tagName!=='A')showT(el);else if(!el)hideT()});
addEventListener('scroll',hideT,{passive:true});addEventListener('keydown',e=>{if(e.key==='Escape')hideT()});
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
        let (xa, xb) = (sx(a, max_a, l, pw), sx(b, max_a, l, pw));
        let (ta, tb) = label_x(xa, xb, &format!("{a:.1}"), &format!("{b:.1}"));
        for (val, x, tx, cls) in [(a, xa, ta, "s"), (b, xb, tb, "g")] {
            s.push_str(&format!("<circle class=\"dot al {cls}\" cx=\"{x:.1}\" cy=\"{y}\" r=\"6\"/><text class=\"vl\" x=\"{tx:.1}\" y=\"{}\" text-anchor=\"middle\">{val:.1}</text>", y - 18.0));
        }
    }
    s.push_str(&format!("<text class=\"axt\" x=\"{:.1}\" y=\"{}\" text-anchor=\"middle\">{}</text></svg>", l + pw / 2.0, h - 2.0, t("KIV-2-KOPIEN", "KIV-2 COPIES")));
    s
}

/// centres of the value labels above the two allele dots (11 px Plex Mono, 0.6 em per character):
/// where the labels would touch, both move apart by the same amount around their middle, so that
/// 8 px stay between them; the smaller allele stays on the left
fn label_x(xa: f64, xb: f64, a: &str, b: &str) -> (f64, f64) {
    let (wa, wb) = (a.chars().count() as f64 * 6.6, b.chars().count() as f64 * 6.6);
    let need = (wa + wb) / 2.0 + 8.0;
    if xb - xa >= need {
        return (xa, xb);
    }
    let mid = (xa + xb) / 2.0 + (wa - wb) / 4.0;
    (mid - need / 2.0, mid + need / 2.0)
}

/// x of a GRCh38 position in the window on a scale from `l` to `l + w`
fn gx(p: f64, w0: f64, w1: f64, l: f64, w: f64) -> f64 {
    l + (p - w0).clamp(0.0, w1 - w0) / (w1 - w0) * w
}

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

/// round axis values from 0 up to at most top: steps of 1, 2 or 5 times a power of ten
fn ticks(top: f64) -> Vec<f64> {
    let raw = (top / 4.0).max(1e-9);
    let p = 10f64.powf(raw.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0].iter().map(|m| m * p).find(|s| *s >= raw).unwrap();
    (0..).map(|i| i as f64 * step).take_while(|v| *v <= top).collect()
}

/// one box of a box plot at x (centre) with width w, from the five values of details::tukey:
/// whiskers to the furthest value within 1.5 x the box, box 25 % to 75 %, line at the median
fn boxmark(x: f64, w: f64, q: &Value, y: &dyn Fn(f64) -> f64, cls: &str) -> String {
    let v: Vec<f64> = q.as_array().map(|a| a.iter().map(num).collect()).unwrap_or_default();
    if v.len() != 5 {
        return String::new();
    }
    let (x0, hw) = (x - w / 2.0, w / 2.0);
    format!(
        "<g class=\"bx{cls}\"><line class=\"wh\" x1=\"{x:.1}\" y1=\"{:.1}\" x2=\"{x:.1}\" y2=\"{:.1}\"/><line class=\"wh\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\"/><line class=\"wh\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\"/><rect class=\"bb\" x=\"{x0:.1}\" y=\"{:.1}\" width=\"{w:.1}\" height=\"{:.1}\" rx=\"2\"/><line class=\"md\" x1=\"{x0:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\"/></g>",
        y(v[0]), y(v[4]),
        x - hw / 2.0, y(v[0]), x + hw / 2.0, y(v[0]),
        x - hw / 2.0, y(v[4]), x + hw / 2.0, y(v[4]),
        y(v[3]), (y(v[1]) - y(v[3])).max(1.0),
        y(v[2]), x0 + w, y(v[2])
    )
}

/// gene map of the window (LPA, its KIV-2 block with the six copies of GRCh38, the three variants)
/// over the depth of the 10-kb blocks of the single-copy 31-mers on the same positions
fn fig_map(det: &Value, rep: &Value, de: bool) -> String {
    let t = |d: &'static str, e: &'static str| if de { d } else { e };
    let m = &det["map"];
    let (w0, w1) = (num(&m["window"][0]), num(&m["window"][1]));
    let (w, l, pw) = (860.0, 70.0, 770.0);
    let x = |p: f64| gx(p, w0, w1, l, pw);
    let h = 320.0;
    let mut s = format!("<svg viewBox=\"0 0 {w} {h}\" width=\"{w}\" role=\"img\" aria-label=\"{}\">", t("Genkarte von LPA und Tiefe je 10-kb-Block", "Gene map of LPA and depth per 10 kb block"));
    // track: variants (labels in rows so that neighbours do not overlap)
    let vars = rep["variants"].as_array().cloned().unwrap_or_default();
    let mut vx: Vec<(f64, String, bool)> = vars.iter().map(|v| (x(num(&v["pos_grch38"])), v["id"].as_str().unwrap_or("").to_string(), v["alt_alleles"].as_u64().unwrap_or(0) > 0)).collect();
    vx.sort_by(|a, b| a.0.total_cmp(&b.0));
    let gy = 78.0;
    let mut last = f64::MIN;
    let mut row = 0;
    for (px, id, carried) in &vx {
        row = if px - last < 90.0 { row + 1 } else { 0 };
        last = *px;
        let ly = 16.0 + row as f64 * 16.0;
        s.push_str(&format!("<line class=\"sep\" x1=\"{px:.1}\" y1=\"{:.1}\" x2=\"{px:.1}\" y2=\"{}\"/><text class=\"vl{}\" x=\"{px:.1}\" y=\"{ly:.1}\" text-anchor=\"middle\">{}</text>", ly + 4.0, gy - 10.0, if *carried { " bad" } else { "" }, esc(id)));
    }
    // track: window, gene, KIV-2 block, copies
    s.push_str(&format!("<text class=\"axt\" x=\"0\" y=\"{}\">LPA</text><line class=\"grid\" x1=\"{l}\" y1=\"{gy}\" x2=\"{}\" y2=\"{gy}\"/>", gy + 4.0, l + pw));
    let (g0, g1) = (x(num(&m["lpa_gene"][0])), x(num(&m["lpa_gene"][1])));
    s.push_str(&format!("<rect class=\"gb a\" x=\"{g0:.1}\" y=\"{}\" width=\"{:.1}\" height=\"20\" rx=\"3\"/>", gy - 10.0, g1 - g0));
    let (k0, k1) = (x(num(&m["kiv2_block"][0])), x(num(&m["kiv2_block"][1])));
    s.push_str(&format!("<rect class=\"gb b\" x=\"{k0:.1}\" y=\"{}\" width=\"{:.1}\" height=\"20\" rx=\"3\"/>", gy - 10.0, k1 - k0));
    for c in m["kiv2_copies_grch38"].as_array().cloned().unwrap_or_default() {
        let cx = x(num(&c));
        s.push_str(&format!("<line class=\"fw\" x1=\"{cx:.1}\" y1=\"{}\" x2=\"{cx:.1}\" y2=\"{}\"/>", gy - 6.0, gy + 6.0));
    }
    s.push_str(&format!(
        "<text class=\"gc\" x=\"{:.1}\" y=\"{}\" text-anchor=\"middle\">{} {:.1}</text>",
        (k0 + k1) / 2.0,
        gy + 26.0,
        t("KIV-2-Block:", "KIV-2 block:"),
        num(&rep["kiv2"]["kiv2"])
    ));
    s.push_str(&format!("<text class=\"gc\" x=\"{:.1}\" y=\"{}\" text-anchor=\"middle\">{}</text>", (g0 + k0) / 2.0, gy + 26.0, t("Einzelkopie-Teil", "single-copy part")));
    // track: block depths
    let blocks = det["blocks"].as_array().cloned().unwrap_or_default();
    let used: Vec<f64> = blocks.iter().filter(|b| b["used"] == true).map(|b| num(&b["depth"])).collect();
    let mean = if used.is_empty() { 0.0 } else { used.iter().sum::<f64>() / used.len() as f64 };
    let top = blocks.iter().map(|b| num(&b["box"][4])).fold(mean * 1.3, f64::max).max(1.0) * 1.05;
    let (by0, by1) = (160.0, 280.0);
    let y = |v: f64| by1 - v / top * (by1 - by0);
    s.push_str(&format!("<text class=\"axt\" x=\"0\" y=\"{}\">{}</text>", by0 - 22.0, t("TIEFE JE 10 KB", "DEPTH PER 10 KB")));
    for v in ticks(top) {
        s.push_str(&format!("<line class=\"grid\" x1=\"{l}\" y1=\"{:.1}\" x2=\"{}\" y2=\"{:.1}\"/><text class=\"ax\" x=\"{}\" y=\"{:.1}\" text-anchor=\"end\">{v:.0}</text>", y(v), l + pw, y(v), l - 6.0, y(v) + 4.0));
    }
    for b in &blocks {
        let (bx0, bx1) = (x(num(&b["start"])), x(num(&b["end"]) + 1.0));
        s.push_str(&boxmark((bx0 + bx1) / 2.0, (bx1 - bx0 - 10.0).max(4.0), &b["box"], &y, if b["used"] == true { "" } else { " off" }));
    }
    s.push_str(&format!("<line class=\"mean\" x1=\"{l}\" y1=\"{:.1}\" x2=\"{}\" y2=\"{:.1}\"/>", y(mean), l + pw, y(mean)));
    // axis in Mb
    let mut p = (w0 / 50_000.0).ceil() * 50_000.0;
    while p <= w1 {
        let px = x(p);
        s.push_str(&format!("<line class=\"grid\" x1=\"{px:.1}\" y1=\"{by1}\" x2=\"{px:.1}\" y2=\"{}\"/><text class=\"ax\" x=\"{px:.1}\" y=\"{}\" text-anchor=\"middle\">{:.2}</text>", by1 + 5.0, by1 + 18.0, p / 1e6));
        p += 50_000.0;
    }
    s.push_str(&format!("<text class=\"axt\" x=\"{:.1}\" y=\"{}\" text-anchor=\"middle\">{}</text></svg>", l + pw / 2.0, h - 4.0, t("CHR6, GRCH38, MB", "CHR6, GRCH38, MB")));
    s
}

/// reads for the reference and the variant base at each of the three sites
fn fig_votes(det: &Value, rep: &Value, de: bool) -> String {
    let t = |d: &'static str, e: &'static str| if de { d } else { e };
    let vars = det["variants"].as_array().cloned().unwrap_or_default();
    let calls = rep["variants"].as_array().cloned().unwrap_or_default();
    let (w, l, pw) = (860.0, 120.0, 600.0);
    let h = 40.0 + vars.len() as f64 * 44.0;
    let max = vars.iter().map(|v| num(&v["reads_ref"]) + num(&v["reads_alt"])).fold(1.0, f64::max);
    let mut s = format!("<svg viewBox=\"0 0 {w} {h}\" width=\"{w}\" role=\"img\" aria-label=\"{}\">", t("Reads je Variante", "Reads per variant"));
    for (i, v) in vars.iter().enumerate() {
        let y = 20.0 + i as f64 * 44.0;
        let (r, a) = (num(&v["reads_ref"]), num(&v["reads_alt"]));
        let (wr, wa) = (r / max * pw, a / max * pw);
        s.push_str(&format!("<text class=\"gt\" x=\"0\" y=\"{}\">{}</text>", y + 15.0, esc(v["id"].as_str().unwrap_or(""))));
        s.push_str(&format!("<rect class=\"vr\" x=\"{l}\" y=\"{y}\" width=\"{wr:.1}\" height=\"20\" rx=\"3\"/><rect class=\"va\" x=\"{:.1}\" y=\"{y}\" width=\"{wa:.1}\" height=\"20\" rx=\"3\"/>", l + wr));
        let call = calls.iter().find(|c| c["id"] == v["id"]).map(|c| val(&c["call"])).unwrap_or_default();
        s.push_str(&format!("<text class=\"gc\" x=\"{:.1}\" y=\"{}\">{r:.0} / {a:.0} · {}</text>", l + wr + wa + 10.0, y + 15.0, esc(&call)));
    }
    s.push_str(&format!("<text class=\"axt\" x=\"{:.1}\" y=\"{}\" text-anchor=\"middle\">{}</text></svg>", l + pw / 2.0, h - 4.0, t("READS: REFERENZ / VARIANTE · GENOTYP", "READS: REFERENCE / VARIANT · GENOTYPE")));
    s
}

/// allele markers per fraction of the KIV-2 depth; a split shows as two peaks at p and 1 - p
fn fig_markers(det: &Value, de: bool) -> String {
    let t = |d: &'static str, e: &'static str| if de { d } else { e };
    let a = &det["alleles"];
    let hist: Vec<f64> = a["histogram"].as_array().cloned().unwrap_or_default().iter().map(num).collect();
    let (w, l, pw, y0, y1) = (860.0, 60.0, 780.0, 20.0, 190.0);
    let h = 230.0;
    // the outer bins (markers absent or in every copy) dwarf the rest: scale to the inner ones
    let inner = hist.iter().enumerate().filter(|(i, _)| (4..46).contains(i)).map(|(_, v)| *v).fold(4.0, f64::max) * 1.15;
    let y = |v: f64| y1 - v.min(inner) / inner * (y1 - y0);
    let bw = pw / hist.len().max(1) as f64;
    let mut s = format!("<svg viewBox=\"0 0 {w} {h}\" width=\"{w}\" role=\"img\" aria-label=\"{}\">", t("Verteilung der Allel-Marker", "Distribution of the allele markers"));
    let xo = |f: f64| l + f * pw;
    s.push_str(&format!("<rect class=\"band\" x=\"{l}\" y=\"{y0}\" width=\"{:.1}\" height=\"{}\"/><rect class=\"band\" x=\"{:.1}\" y=\"{y0}\" width=\"{:.1}\" height=\"{}\"/>", 0.08 * pw, y1 - y0, xo(0.92), 0.08 * pw, y1 - y0));
    for (i, v) in hist.iter().enumerate() {
        let bx = l + i as f64 * bw;
        s.push_str(&format!("<rect class=\"bk\" x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\"/>", bx + 1.0, y(*v), bw - 2.0, y1 - y(*v)));
        if *v > inner {
            s.push_str(&format!("<text class=\"ax\" x=\"{:.1}\" y=\"{}\" text-anchor=\"middle\">{v:.0}</text>", bx + bw / 2.0, y0 - 6.0));
        }
    }
    for v in ticks(inner / 1.15) {
        s.push_str(&format!("<line class=\"grid\" x1=\"{l}\" y1=\"{:.1}\" x2=\"{}\" y2=\"{:.1}\"/><text class=\"ax\" x=\"{}\" y=\"{:.1}\" text-anchor=\"end\">{v:.0}</text>", y(v), l + pw, y(v), l - 6.0, y(v) + 4.0));
    }
    s.push_str(&format!("<text class=\"axt\" x=\"{:.1}\" y=\"10\" text-anchor=\"middle\">{}</text>", l + pw / 2.0, t("ANZAHL MARKER JE 0,02", "NUMBER OF MARKERS PER 0.02")));
    if let Some(p) = a["split_fraction"].as_f64() {
        for f in [p, 1.0 - p] {
            s.push_str(&format!("<line class=\"pk\" x1=\"{:.1}\" y1=\"{y0}\" x2=\"{:.1}\" y2=\"{y1}\"/>", xo(f), xo(f)));
        }
    }
    for f in [0.0, 0.25, 0.5, 0.75, 1.0] {
        s.push_str(&format!("<text class=\"ax\" x=\"{:.1}\" y=\"{}\" text-anchor=\"middle\">{f:.2}</text>", xo(f), y1 + 16.0));
    }
    s.push_str(&format!("<text class=\"axt\" x=\"{:.1}\" y=\"{}\" text-anchor=\"middle\">{}</text></svg>", l + pw / 2.0, h - 4.0, t("ANTEIL AN DER KIV-2-TIEFE", "FRACTION OF THE KIV-2 DEPTH")));
    s
}

/// copies estimated along the KIV-2 repeat unit (median per 250 bases) against the total
fn fig_profile(det: &Value, rep: &Value, de: bool) -> String {
    let t = |d: &'static str, e: &'static str| if de { d } else { e };
    let bins = det["kiv2_profile"]["bins"].as_array().cloned().unwrap_or_default();
    let unit = num(&det["map"]["kiv2_unit"]).max(1.0);
    let cn = num(&rep["kiv2"]["kiv2"]);
    let (w, l, pw, y0, y1) = (860.0, 60.0, 780.0, 16.0, 170.0);
    let h = 210.0;
    let top = bins.iter().filter_map(|b| b["box"][4].as_f64()).fold(cn * 1.3, f64::max).max(1.0) * 1.05;
    let y = |v: f64| y1 - v / top * (y1 - y0);
    let bw = num(&det["kiv2_profile"]["bin"]);
    let mut s = format!("<svg viewBox=\"0 0 {w} {h}\" width=\"{w}\" role=\"img\" aria-label=\"{}\">", t("KIV-2-Kopien entlang der Wiederholung", "KIV-2 copies along the repeat"));
    for v in ticks(top) {
        s.push_str(&format!("<line class=\"grid\" x1=\"{l}\" y1=\"{:.1}\" x2=\"{}\" y2=\"{:.1}\"/><text class=\"ax\" x=\"{}\" y=\"{:.1}\" text-anchor=\"end\">{v:.0}</text>", y(v), l + pw, y(v), l - 6.0, y(v) + 4.0));
    }
    s.push_str(&format!("<text class=\"axt\" x=\"0\" y=\"10\">{}</text>", t("KIV-2-KOPIEN", "KIV-2 COPIES")));
    s.push_str(&format!("<line class=\"mean\" x1=\"{l}\" y1=\"{:.1}\" x2=\"{}\" y2=\"{:.1}\"/>", y(cn), l + pw, y(cn)));
    for b in &bins {
        let ww = bw / unit * pw;
        s.push_str(&boxmark(l + num(&b["start"]) / unit * pw + ww / 2.0, (ww - 10.0).max(4.0), &b["box"], &y, ""));
    }
    let mut p = 0.0;
    while p <= unit {
        s.push_str(&format!("<text class=\"ax\" x=\"{:.1}\" y=\"{}\" text-anchor=\"middle\">{:.0}</text>", l + p / unit * pw, y1 + 16.0, p));
        p += 1000.0;
    }
    s.push_str(&format!("<text class=\"axt\" x=\"{:.1}\" y=\"{}\" text-anchor=\"middle\">{}</text></svg>", l + pw / 2.0, h - 4.0, t("POSITION IN DER KIV-2-WIEDERHOLUNG (BASEN)", "POSITION IN THE KIV-2 REPEAT (BASES)")));
    s
}

/// the value of the head cell "Input": `FILE · ASSEMBLY · reference: built in` (the same line in all
/// four tools); FASTQ has no assembly; a given reference FASTA is named instead of "built in". From
/// the run log (mode and inputs of the header, the build decided from the BAM/CRAM header); a result
/// without run log shows only "-".
fn input_line(inputs: &[Value], log: &[Value], de: bool) -> String {
    let t = |d: &'static str, e: &'static str| if de { d } else { e };
    let Some(hd) = log.iter().find(|e| e["kind"] == "header") else { return "-".into() };
    let name = |x: &Value| esc(x["name"].as_str().unwrap_or("-"));
    let aligned = hd["mode"] == "bam/cram";
    let files: Vec<String> = inputs.iter().take(if aligned { 1 } else { inputs.len() }).map(name).collect();
    let mut parts = vec![if files.is_empty() { "-".to_string() } else { files.join(", ") }];
    if aligned {
        let build = log.iter().find(|e| e["kind"] == "decision" && e["subject"] == "reference").and_then(|e| e["values"]["build"].as_str());
        match build {
            Some("GRCh37") => parts.push(t("GRCh37, auf GRCh38 umgerechnet", "GRCh37, lifted to GRCh38").into()),
            Some(b) => parts.push(esc(b)),
            None => {}
        }
    }
    let reference = match inputs.get(1).filter(|_| aligned) {
        Some(fa) => name(fa),
        None => t("eingebaut", "built&nbsp;in").into(),
    };
    parts.push(format!("{} {reference}", t("Referenz:", "reference:")));
    nw_join(&parts)
}

fn one(rep: &Value, part: &Value, det: &Value, log: &[Value], de: bool) -> String {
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
    let all_in = list(&h["inputs"]);
    let mut in_tip: Vec<String> = all_in.iter().map(|x| format!("{} · {} bytes · crc32 {} ({})", x["name"].as_str().unwrap_or(""), val(&x["bytes"]), val(&x["crc32"]), val(&x["crc32_scope"]))).collect();
    in_tip.push(t("Referenz: im Programm eingebautes Fenster von GRCh38 um das LPA-Gen (chr6:160 450 000-160 700 000); GRCh37-Eingaben werden umgerechnet.", "Reference: window of GRCh38 around the LPA gene built into the program (chr6:160,450,000-160,700,000); GRCh37 input is converted.").into());
    let input = input_line(&all_in, log, de);
    let crc = h["result"]["crc32"].as_str().unwrap_or("").to_uppercase();
    let qok = part["quality"]["ok"].as_bool();
    let cells = [
        (tip(t("Probe", "Sample"), t("Name der Probe, aus dem Namen der Ausgabedateien.", "Name of the sample, from the name of the output files.")), esc(sample)),
        (tip(t("Berichtsnummer", "Report number"), t("Prüfsumme (CRC32) der Ergebnisdatei: gleiches Ergebnis, gleiche Nummer; jede Änderung gibt eine andere.", "Checksum (CRC32) of the result file: same result, same number; any change gives another.")), format!("LPA-{}", esc(&crc))),
        (tip(t("Eingabe", "Input"), &in_tip.join("\n")), input),
        (tip(t("Laufzeit", "Run time"), t("Dauer des Laufs von der Eingabe bis zum Ergebnis.", "Time of the run from input to result.")), h["runtime_s"].as_f64().map(|s| format!("{s:.1} s")).unwrap_or("-".into())),
        (tip(t("Software", "Software"), &format!("lpa-wgs {} · commit {}", val(&rep["version"]), val(&h["commit"]))), format!("lpa-wgs {}", esc(&val(&rep["version"])))),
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
    // the input line is longer than the other values: it takes two columns
    for (i, (a, b)) in cells.into_iter().enumerate() {
        o.push_str(&format!("<div{}><span>{a}</span><b>{b}</b></div>", if i == 2 { " class=\"w2\"" } else { "" }));
    }
    o.push_str("</div>\n");
    let has_det = det.is_object();
    if has_det {
        o.push_str(&format!(
            "<nav class=\"tabs seg\"><label for=\"T-r\" data-tab=\"r\">{}</label><label for=\"T-d\" data-tab=\"d\">{}</label></nav>\n",
            t("Ergebnis", "Result"),
            t("Details", "Details")
        ));
    }
    o.push_str("<section class=\"tab-r\">\n");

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

    if has_det {
        o.push_str(&format!(
            "<h2>{}</h2>\n<div class=\"panel fig\">{}<div class=\"keys\"><span><i class=\"a\"></i>{}</span><span><i class=\"b\"></i>{}</span><span><i class=\"fw\"></i>{}</span><span><i class=\"bxk\"></i>{}</span><span><i class=\"bko\"></i>{}</span><span><i class=\"mn\"></i>{}</span></div><p class=\"note\">{}</p></div>\n",
            t("LPA-Gen und Tiefe", "LPA gene and depth"),
            fig_map(det, rep, de),
            t("LPA-Gen", "LPA gene"),
            t("KIV-2-Block", "KIV-2 block"),
            t("KIV-2-Kopie in GRCh38", "KIV-2 copy in GRCh38"),
            t("Tiefe je 10-kb-Block: Kasten 25–75 %, Strich Median, Antennen bis zum äußersten Wert innerhalb 1,5 × Kastenlänge", "depth per 10 kb block: box 25–75 %, line median, whiskers to the furthest value within 1.5 × the box length"),
            t("Block mit zu wenig 31-meren, nicht verwendet", "block with too few 31-mers, not used"),
            t("Mittel", "mean"),
            t(
                "Oben die Lage im Fenster von GRCh38; Varianten, die diese Probe trägt, sind orange. Unten als Boxplot die Zählungen der Einzelkopie-31-mere je 10-kb-Block: Die Schwankung der Blockmittel um das Mittel bestimmt die Breite des 95-%-Intervalls. Der KIV-2-Block selbst hat keine Einzelkopie-31-mere; seine Kopien folgen aus seiner Tiefe im Verhältnis zu diesem Mittel.",
                "Top: position in the GRCh38 window; variants this sample carries are orange. Bottom, as box plots, the counts of the single-copy 31-mers per 10 kb block: the spread of the block means around the mean sets the width of the 95 % interval. The KIV-2 block itself has no single-copy 31-mers; its copies follow from its depth relative to this mean."
            )
        ));
        o.push_str(&format!(
            "<h2>{}</h2>\n<div class=\"panel fig\">{}<div class=\"keys\"><span><i class=\"vr\"></i>{}</span><span><i class=\"va\"></i>{}</span></div><p class=\"note\">{}</p></div>\n",
            t("Reads je Variante", "Reads per variant"),
            fig_votes(det, rep, de),
            t("Reads mit Referenzbase", "reads with the reference base"),
            t("Reads mit Variante", "reads with the variant"),
            t(
                "Jeder Read zählt einmal, für die Base, die die meisten seiner 31-mere an der Stelle tragen. 0/0: fast nur Referenz, 0/1: etwa halb und halb, 1/1: fast nur Variante.",
                "Every read counts once, for the base most of its 31-mers at the site carry. 0/0: nearly only reference, 0/1: about half and half, 1/1: nearly only variant."
            )
        ));
        if al.is_object() {
            o.push_str(&format!("<h2>{}</h2>\n<div class=\"panel fig\">{}{}</div>\n", t("Trennung der Allele", "Split of the alleles"), fig_markers(det, de), markers_note(de)));
        }
    }

    // tables of the report part
    for x in list(&part["results"]).iter().filter(|x| x["kind"] == "table") {
        let head: Vec<String> = list(&x["columns"]).iter().map(&r).collect();
        let rows: Vec<Vec<String>> = list(&x["rows"]).iter().map(|row| list(row).iter().map(|c| if c.is_object() { r(c) } else { esc(&val(c)) }).collect()).collect();
        o.push_str(&format!("<h2>{}</h2>\n{}", r(&x["title"]), grid(&head, &rows)));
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
    o.push_str("</section>\n");
    if has_det {
        o.push_str(&details_tab(rep, det, log, de));
    }
    let cite = if DOI.is_empty() { format!("<a href=\"{REPO}\">{REPO}</a>") } else { format!("DOI <a href=\"https://doi.org/{DOI}\">{DOI}</a>") };
    o.push_str(&format!(
        "<footer><p>lpa-wgs {} · Peter Jungwirth, PJ Labs, ORCID <a href=\"https://orcid.org/{ORCID}\">{ORCID}</a> · {} · {} {} · crc32 {}</p></footer>\n",
        esc(&val(&rep["version"])),
        cite,
        t("Ergebnisdatei", "Result file"),
        esc(&val(&h["result"]["file"])),
        esc(&val(&h["result"]["crc32"]))
    ));
    o
}

/// a table in a panel. A column is set right, head and cells alike, when all its cells are numbers
/// (or a mark or "-"); otherwise left, so that head and values of a column always line up.
fn grid(head: &[String], rows: &[Vec<String>]) -> String {
    let numeric = |c: &str| {
        let c = c.trim();
        matches!(c, "-" | "✓" | "✗" | "") || (c.trim_start_matches('-').starts_with(|ch: char| ch.is_ascii_digit()) && c.chars().all(|ch| ch.is_ascii_digit() || " .,/()-–".contains(ch)))
    };
    let right: Vec<bool> = (0..head.len()).map(|i| i > 0 && rows.iter().any(|r| r.get(i).is_some_and(|c| c.starts_with(|ch: char| ch.is_ascii_digit() || ch == '-'))) && rows.iter().all(|r| r.get(i).is_none_or(|c| numeric(c)))).collect();
    let mut o = String::from("<div class=\"panel\"><table><thead><tr>");
    for (i, h) in head.iter().enumerate() {
        o.push_str(&format!("<th{}>{h}</th>", if right[i] { " class=\"n\"" } else { "" }));
    }
    o.push_str("</tr></thead><tbody>");
    for r in rows {
        o.push_str("<tr>");
        for (i, c) in r.iter().enumerate() {
            o.push_str(&format!("<td class=\"{}\">{c}</td>", if i == 0 { "g" } else if right.get(i) == Some(&true) { "n" } else { "" }));
        }
        o.push_str("</tr>");
    }
    o.push_str("</tbody></table></div>\n");
    o
}

fn markers_note(de: bool) -> String {
    format!(
        "<div class=\"keys\"><span><i class=\"bkk\"></i>{}</span><span><i class=\"pkk\"></i>{}</span><span><i class=\"band\"></i>{}</span></div><p class=\"note\">{}</p>",
        if de { "Allel-Marker je Anteil" } else { "allele markers per fraction" },
        if de { "Trennung p und 1 − p" } else { "split p and 1 − p" },
        if de { "nicht gewertet (unter 0,08, über 0,92)" } else { "not counted (below 0.08, above 0.92)" },
        if de {
            "Ein Marker, der in allen Kopien des einen Allels steckt und im anderen fehlt, zählt beim Anteil p = Kopien dieses Allels / alle Kopien. Häufen sich Marker bei p und bei 1 − p, trennt das Programm die Kopien so auf die Allele auf; ohne zwei Gipfel bleibt die Aufteilung offen. Balken über dem Rand sind abgeschnitten, ihre Zahl steht darüber."
        } else {
            "A marker that is in all copies of one allele and missing in the other counts at fraction p = copies of that allele / all copies. When markers pile up at p and at 1 − p, the program splits the copies between the alleles that way; without two peaks the split stays open. Bars above the frame are cut, their number is written above."
        }
    )
}

/// the tab "Details": the measurements behind every result, the decisions of the run and its parameters
fn details_tab(rep: &Value, det: &Value, log: &[Value], de: bool) -> String {
    let t = |d: &'static str, e: &'static str| if de { d } else { e };
    let empty = vec![];
    let list = |v: &Value| v.as_array().unwrap_or(&empty).clone();
    let mut o = String::from("<section class=\"tab-d\">\n");
    let table = |o: &mut String, head: &[&str], rows: Vec<Vec<String>>| {
        let head: Vec<String> = head.iter().map(|h| h.to_string()).collect();
        o.push_str(&grid(&head, &rows));
    };

    o.push_str(&format!(
        "<h2>{}</h2>\n<div class=\"panel fig\">{}<div class=\"keys\"><span><i class=\"bxk\"></i>{}</span><span><i class=\"mn\"></i>{}</span></div><p class=\"note\">{}</p></div>\n",
        t("KIV-2-Kopien entlang der Wiederholung", "KIV-2 copies along the repeat"),
        fig_profile(det, rep, de),
        t("Kopien je 250 Basen: Kasten 25–75 %, Strich Median, Antennen bis zum äußersten 31-mer innerhalb 1,5 × Kastenlänge", "copies per 250 bases: box 25–75 %, line median, whiskers to the furthest 31-mer within 1.5 × the box length"),
        t("Ergebnis beider Chromosomen", "result of both chromosomes"),
        t(
            "Jedes KIV-2-31-mer schätzt die Kopien für sich: 2 × Zählung / Einzelkopie-Tiefe. Liegen die Kästen gleichmäßig um das Ergebnis, ist jeder Teil der Wiederholung in allen Kopien gleich oft da. Einbrüche zeigen Stellen, an denen sich die Kopien dieser Probe von GRCh38 unterscheiden; sie gehen ins Mittel ein.",
            "Each KIV-2 31-mer estimates the copies on its own: 2 × count / single-copy depth. When the boxes lie evenly around the result, every part of the repeat is present equally often in all copies. Dips show places where the copies of this sample differ from GRCh38; they enter the mean."
        )
    ));

    let a = &det["alleles"];
    o.push_str(&format!("<h2>{}</h2>\n<div class=\"panel fig\">{}{}</div>\n", t("Allel-Marker", "Allele markers"), fig_markers(det, de), markers_note(de)));
    table(
        &mut o,
        &[t("Größe", "Quantity"), t("Wert", "Value")],
        vec![
            vec![t("Trennung eingeschaltet (LPA_ALLELES)", "split switched on (LPA_ALLELES)").into(), if a["on"] == true { "✓".into() } else { "✗".into() }],
            vec![t("Allel-Marker im Programm", "allele markers in the program").into(), val(&a["markers"])],
            vec![t("Anteil p des kleineren Allels", "fraction p of the smaller allele").into(), a["split_fraction"].as_f64().map(|p| format!("{p:.3}")).unwrap_or("-".into())],
            vec![t("Marker im schwächeren Gipfel (mindestens 40)", "markers in the weaker peak (at least 40)").into(), val(&a["support"])],
        ],
    );

    o.push_str(&format!("<h2>{}</h2>\n", t("Tiefe je 10-kb-Block", "Depth per 10 kb block")));
    let blocks = list(&det["blocks"]);
    let used: Vec<f64> = blocks.iter().filter(|b| b["used"] == true).map(|b| num(&b["depth"])).collect();
    let mean = if used.is_empty() { 1.0 } else { used.iter().sum::<f64>() / used.len() as f64 };
    table(
        &mut o,
        &[t("Block (GRCh38)", "Block (GRCh38)"), t("31-mere", "31-mers"), t("Tiefe", "Depth"), t("zum Mittel", "to the mean"), t("verwendet", "used")],
        blocks
            .iter()
            .map(|b| {
                vec![
                    format!("{}–{}", num(&b["start"]) as u64, num(&b["end"]) as u64),
                    val(&b["kmers"]),
                    format!("{:.2}", num(&b["depth"])),
                    format!("{:.3}", num(&b["depth"]) / mean),
                    if b["used"] == true { "✓".into() } else { t("zu wenig 31-mere", "too few 31-mers").into() },
                ]
            })
            .collect(),
    );

    o.push_str(&format!("<h2>{}</h2>\n", t("Varianten im Detail", "Variants in detail")));
    table(
        &mut o,
        &[t("Variante", "Variant"), t("Reads Ref.", "Reads ref."), t("Reads Var.", "Reads var."), t("31-mere Ref./Var.", "31-mers ref./var."), t("Median Ref.", "Median ref."), t("Median Var.", "Median var.")],
        list(&det["variants"])
            .iter()
            .map(|v| vec![esc(&val(&v["id"])), val(&v["reads_ref"]), val(&v["reads_alt"]), format!("{} / {}", val(&v["kmers_ref"]), val(&v["kmers_alt"])), val(&v["median_ref"]), val(&v["median_alt"])])
            .collect(),
    );

    o.push_str(&format!("<h2>{}</h2>\n", t("Reads und 31-mere", "Reads and 31-mers")));
    let r = &det["reads"];
    let hits = &r["hits"];
    table(
        &mut o,
        &[t("Größe", "Quantity"), t("Wert", "Value")],
        vec![
            vec![t("Read-Paare", "read pairs").into(), val(&r["read_pairs"])],
            vec![t("Reads", "reads").into(), val(&r["reads"])],
            vec![t("31-mere gelesen", "31-mers read").into(), val(&r["kmers"])],
            vec![t("Treffer KIV-2-31-mere", "hits KIV-2 31-mers").into(), val(&hits["kiv2"])],
            vec![t("Treffer Einzelkopie-31-mere", "hits single-copy 31-mers").into(), val(&hits["norm"])],
            vec![t("Treffer Varianten (Ref./Var.)", "hits variants (ref./var.)").into(), format!("{} / {}", val(&hits["snp_ref"]), val(&hits["snp_alt"]))],
            vec![t("Treffer Allel-Marker", "hits allele markers").into(), val(&hits["marker"])],
            vec![t("KIV-2-31-mere (davon ohne Zählung)", "KIV-2 31-mers (of them without count)").into(), format!("{} ({})", val(&r["kiv2_31mers"]), val(&r["kiv2_31mers_zero"]))],
            vec![t("Einzelkopie-31-mere", "single-copy 31-mers").into(), val(&r["norm_31mers"])],
        ],
    );

    let decisions: Vec<&Value> = log.iter().filter(|e| e["kind"] == "decision").collect();
    if !decisions.is_empty() {
        o.push_str(&format!("<h2>{}</h2>\n<div class=\"panel prose\">", t("Entscheidungen des Programms", "Decisions of the program")));
        if de {
            o.push_str("<p>Aus dem Protokoll PREFIX.log.jsonl, im Wortlaut (Englisch).</p>");
        }
        o.push_str("<ul>");
        for d in decisions {
            o.push_str(&format!("<li><b>{} · {}</b>: {} <span class=\"note\">({})</span></li>", esc(&val(&d["step"])), esc(&val(&d["subject"])), esc(&val(&d["decision"])), esc(&val(&d["reason"]))));
        }
        o.push_str("</ul></div>\n");
    }
    if let Some(hd) = log.iter().find(|e| e["kind"] == "header") {
        o.push_str(&format!("<h2>{}</h2>\n", t("Parameter des Laufs", "Parameters of the run")));
        let mut rows: Vec<Vec<String>> = vec![];
        if let Some(m) = hd["parameters"].as_object() {
            for (k, v) in m {
                rows.push(vec![esc(k), esc(&if v.is_string() { val(v) } else { v.to_string() })]);
            }
        }
        if let Some(m) = hd["environment_set"].as_object() {
            for (k, v) in m {
                rows.push(vec![esc(k), esc(&val(v))]);
            }
        }
        rows.push(vec![t("Befehl", "command").into(), esc(&list(&hd["command"]).iter().map(val).collect::<Vec<_>>().join(" "))]);
        table(&mut o, &[t("Parameter", "Parameter"), t("Wert", "Value")], rows);
    }
    o.push_str("</section>\n");
    o
}

/// the page from the result and its report part; first language from `LPA_WGS_LANG` (de/en) or `LANG`
pub fn render(rep: &Value, part: &Value, det: &Value, log: &[Value]) -> String {
    let lang = std::env::var("LPA_WGS_LANG").or_else(|_| std::env::var("LANG")).unwrap_or_default().to_ascii_lowercase();
    let first = if lang.starts_with("de") { "de" } else { "en" };
    let css = CSS.replace("F400", &b64(FONT400)).replace("F500", &b64(FONT500)) + EXTRA_CSS;
    let sample = esc(part["head"]["sample"].as_str().unwrap_or(""));
    let crc = esc(&part["head"]["result"]["crc32"].as_str().unwrap_or("").to_uppercase());
    let mut o = format!(
        "<!DOCTYPE html>\n<html lang=\"{first}\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n<title>lpa-wgs · {sample}</title>\n<style>{css}\n@page{{@bottom-left{{content:'{sample} · LPA-{crc} · lpa-wgs · RUO'}}}}</style></head><body>\n<input class=\"sw\" type=\"radio\" name=\"lang\" id=\"L-de\" aria-label=\"Deutsch\"{}><input class=\"sw\" type=\"radio\" name=\"lang\" id=\"L-en\" aria-label=\"English\"{}><input class=\"sw\" type=\"radio\" name=\"tab\" id=\"T-r\" aria-label=\"Ergebnis / Result\" checked><input class=\"sw\" type=\"radio\" name=\"tab\" id=\"T-d\" aria-label=\"Details\">\n<header class=\"bar\"><div class=\"bar-in\"><div class=\"brand\">PJ Labs <i>·</i> lpa-wgs</div><nav class=\"seg lang\"><label for=\"L-de\">Deutsch</label><label for=\"L-en\">English</label></nav></div></header>\n",
        if first == "de" { " checked" } else { "" },
        if first == "en" { " checked" } else { "" }
    );
    o.push_str(&format!("<main lang=\"de\" class=\"l-de\">\n{}</main>\n<main lang=\"en\" class=\"l-en\">\n{}</main>\n", one(rep, part, det, log, true), one(rep, part, det, log, false)));
    o.push_str("<script>");
    o.push_str(JS);
    o.push_str("</script></body></html>\n");
    o
}

const EXTRA_CSS: &str = "
svg .bk{fill:color-mix(in srgb,var(--f4) 55%,var(--surface))}svg .bk.off{fill:none;stroke:var(--line);stroke-dasharray:3 3}svg .mean{stroke:var(--acc);stroke-width:1.6;stroke-dasharray:5 4}svg .pk{stroke:var(--acc);stroke-width:2}
svg .bx .wh{stroke:var(--f4);stroke-width:1.4}svg .bx .bb{fill:color-mix(in srgb,var(--f4) 28%,var(--surface));stroke:var(--f4);stroke-width:1.4}svg .bx .md{stroke:var(--fg);stroke-width:2}svg .bx.off .wh,svg .bx.off .bb{stroke:var(--line);stroke-dasharray:3 3}svg .bx.off .bb{fill:none}svg .bx.off .md{stroke:var(--soft-fg)}
.keys i.bxk{background:color-mix(in srgb,var(--f4) 28%,var(--surface));border-color:var(--f4)}
svg .vr{fill:var(--f4)}svg .va{fill:var(--acc)}
.keys i.bkk{background:color-mix(in srgb,var(--f4) 55%,var(--surface));border-color:transparent}.keys i.bko{border-color:var(--line);border-style:dashed}.keys i.mn{border:0;border-top:2px dashed var(--acc);border-radius:0;height:6px}.keys i.pkk{border:0;border-left:2px solid var(--acc);border-radius:0;width:6px}
.keys i.vr{background:var(--f4);border-color:var(--f4)}.keys i.va{background:var(--acc);border-color:var(--acc)}
svg .small{fill:color-mix(in srgb,var(--acc) 14%,transparent)}svg .dot.al.s{fill:var(--acc)}svg .dot.al.g{fill:var(--f4)}
.keys i.als{background:var(--acc);border-color:var(--acc);border-radius:50%}.keys i.alg{background:var(--f4);border-color:var(--f4);border-radius:50%}.keys i.small{background:color-mix(in srgb,var(--acc) 14%,transparent);border-color:transparent}
";

/// write PREFIX.html (and PREFIX.report.json, which it is built from) from PREFIX.json
pub fn write(prefix: &str) -> Result<(), String> {
    let (_, rep) = crate::report::load(prefix)?;
    crate::report::write(prefix)?;
    let part: Value = serde_json::from_str(&std::fs::read_to_string(format!("{prefix}.report.json")).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    // the measurements and the run log, when the run wrote them (a result of 0.1.0 has neither)
    let det: Value = std::fs::read_to_string(format!("{prefix}.details.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    let log: Vec<Value> = std::fs::read_to_string(format!("{prefix}.log.jsonl")).map(|t| t.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()).unwrap_or_default();
    let out = format!("{prefix}.html");
    std::fs::write(&out, render(&rep, &part, &det, &log)).map_err(|e| format!("{out}: {e}"))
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
    /// the head cell "Input": file, assembly, reference; built in unless a FASTA was given
    #[test]
    fn input_line_names_file_assembly_and_reference() {
        use serde_json::json;
        let f = |n: &str| json!({"name": n});
        let head = |mode: &str| json!({"kind": "header", "mode": mode});
        let build = |b: &str| json!({"kind": "decision", "subject": "reference", "values": {"build": b}});
        let cram = [f("s.cram")];
        assert_eq!(super::input_line(&cram, &[head("bam/cram"), build("GRCh38")], true), "s.cram <span class=\"nw\">·&nbsp;GRCh38</span> <span class=\"nw\">·&nbsp;Referenz: eingebaut</span>");
        assert_eq!(super::input_line(&cram, &[head("bam/cram"), build("GRCh38")], false), "s.cram <span class=\"nw\">·&nbsp;GRCh38</span> <span class=\"nw\">·&nbsp;reference: built&nbsp;in</span>");
        let fa = [f("s.cram"), f("hs38d1.fa")];
        assert_eq!(super::input_line(&fa, &[head("bam/cram"), build("GRCh38")], true), "s.cram <span class=\"nw\">·&nbsp;GRCh38</span> <span class=\"nw\">·&nbsp;Referenz: hs38d1.fa</span>");
        assert_eq!(super::input_line(&cram, &[head("bam/cram"), build("GRCh37")], true), "s.cram <span class=\"nw\">·&nbsp;GRCh37, auf GRCh38 umgerechnet</span> <span class=\"nw\">·&nbsp;Referenz: eingebaut</span>");
        assert_eq!(super::input_line(&cram, &[head("bam/cram"), build("GRCh37")], false), "s.cram <span class=\"nw\">·&nbsp;GRCh37, lifted to GRCh38</span> <span class=\"nw\">·&nbsp;reference: built&nbsp;in</span>");
        let fq = [f("r1.fq.gz"), f("r2.fq.gz")];
        assert_eq!(super::input_line(&fq, &[head("fastq pair")], true), "r1.fq.gz, r2.fq.gz <span class=\"nw\">·&nbsp;Referenz: eingebaut</span>");
        assert_eq!(super::input_line(&[], &[], true), "-", "a result without run log");
    }

    /// head and cells of a column are set the same way: right only when every cell is a number
    #[test]
    fn columns_line_up() {
        let head: Vec<String> = ["a", "b", "c", "d"].iter().map(|s| s.to_string()).collect();
        let rows = vec![vec!["x".to_string(), "12.5".into(), "0/1".into(), "4".into()], vec!["y".to_string(), "-".into(), "1/1".into(), "true".into()]];
        let t = super::grid(&head, &rows);
        assert!(t.contains("<th>a</th><th class=\"n\">b</th><th class=\"n\">c</th><th>d</th>"), "{t}");
        assert!(t.contains("<td class=\"g\">x</td><td class=\"n\">12.5</td><td class=\"n\">0/1</td><td class=\"\">4</td>"), "{t}");
        // every table of the page goes through grid: no cell is set right under a head set left
        assert_eq!(super::CSS.matches("td.n,th.n{text-align:right").count(), 1);
    }

    /// the value labels of two close alleles do not overlap; labels far apart stay above their dots
    #[test]
    fn allele_labels_apart() {
        for (xa, xb) in [(300.0, 300.0), (300.0, 310.0), (300.0, 330.0), (300.0, 500.0)] {
            let (a, b) = super::label_x(xa, xb, "18.6", "19.3");
            assert!(b - a >= 4.0 * 6.6 + 8.0 - 1e-9, "{xa} {xb}: {a} {b}");
            assert!(a <= b);
        }
        assert_eq!(super::label_x(300.0, 500.0, "10.2", "14.4"), (300.0, 500.0));
        // labels of different length: the gap between their edges is 8 px
        let (a, b) = super::label_x(300.0, 300.0, "9.5", "10.0");
        assert!(((b - 13.2) - (a + 9.9) - 8.0).abs() < 1e-9, "{a} {b}");
    }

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

/// the parts of the head cell "Input" (file, assembly, reference): each part is an inline block, so
/// a line breaks between parts first and a part breaks in itself only when it is wider than the cell;
/// the separator goes with the following part (the same in all four tools)
fn nw_join(parts: &[String]) -> String {
    parts.iter().enumerate().map(|(i, p)| if i == 0 { p.clone() } else { format!(" <span class=\"nw\">·&nbsp;{p}</span>") }).collect()
}
