//! paper: the software report as PDF, typeset with Typst inside the program, from the files under
//! validation/results, so that the text cannot drift from the data.
//!
//!     cargo build --release --features paper
//!     lpa-wgs-validate paper [--version V] [--date D] [--doi DOI] [--typ OUT.typ] [--html OUT.html] > docs/paper/lpa-wgs-report.pdf
//!
//! The text lives in report/main.typ; «key» marks a value computed here. The figures are SVG drawn
//! here; figure 1 is drawn from the same schema data as docs/ablauf.html (English labels).
//! Results that are not measured yet (unseen set, run time, whole genomes) are left out of the
//! text with a note, and `--final` refuses to build without them.
use serde_json::Value;
use std::collections::HashMap;

const INK: &str = "#141413";
const SUB: &str = "#56544C";
const LINE: &str = "#D8D5CC";
const GOLD: &str = "#a88600";
const GREY: &str = "#9A978E";
const FONT: &str = "'IBM Plex Mono', monospace";

const MAIN: &str = include_str!("report/main.typ");
const ABLAUF: &str = include_str!("../../../docs/ablauf.html");

const TITLE: &str = "lpa-wgs: KIV-2 copy number and Lp(a) variants of LPA from whole-genome sequencing";

const REFS: [(&str, &str); 10] = [
    ("kronenberg", "Kronenberg F, Mora S, Stroes ESG, et al. Lipoprotein(a) in atherosclerotic cardiovascular disease and aortic stenosis: a European Atherosclerosis Society consensus statement. Eur Heart J. 2022;43(39):3925–3946."),
    ("clarke", "Clarke R, Peden JF, Hopewell JC, et al. Genetic variants associated with Lp(a) lipoprotein level and coronary disease. N Engl J Med. 2009;361(26):2518–2528."),
    ("kyriakou", "Kyriakou T, Seedorf U, Goel A, et al. A common LPA null allele associates with lower lipoprotein(a) levels and coronary artery disease risk. Arterioscler Thromb Vasc Biol. 2014;34(9):2095–2099."),
    ("kilda", "Molitor C, Labidi T, Rimbert A, Cariou B, Di Filippo M, Bardel C. KILDA: identifying KIV-2 repeats from kmers. NAR Genom Bioinform. 2025;7(2):lqaf070."),
    ("hprc", "Liao WW, Asri M, Ebler J, et al. A draft human pangenome reference. Nature. 2023;617:312–324."),
    ("hgsvc", "Logsdon GA, Ebert P, Audano PA, et al. Complex genetic variation in nearly complete human genomes. Nature. 2025;644:430–441."),
    ("kgp", "Byrska-Bishop M, Evani US, Zhao X, et al. High-coverage whole-genome sequencing of the expanded 1000 Genomes Project cohort including 602 trios. Cell. 2022;185(18):3426–3440."),
    ("kgp3", "The 1000 Genomes Project Consortium. A global reference for human genetic variation. Nature. 2015;526:68–74."),
    ("hlawgs", "Jungwirth P. hla-wgs: HLA typing from whole-genome sequencing that states how many fields of each allele are certain. PJ Labs software report. 2026. doi:10.5281/zenodo.24367469."),
    ("kirwgs", "Jungwirth P. kir-wgs: copy number and alleles of every KIR gene from whole-genome sequencing, with a statement of what is certain. PJ Labs software report. 2026. doi:10.5281/zenodo.24661388."),
];

fn read(p: &str) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn text(x: f64, y: f64, s: &str, size: f64, anchor: &str, fill: &str, weight: u32) -> String {
    format!(r#"<text x="{x:.1}" y="{y:.1}" text-anchor="{anchor}" fill="{fill}" style="font-family:{FONT};font-size:{size}px;font-weight:{weight};">{}</text>"#, esc(s))
}

fn rect(x: f64, y: f64, w: f64, h: f64, fill: &str) -> String {
    format!(r#"<rect x="{x:.1}" y="{y:.1}" width="{:.1}" height="{h:.1}" fill="{fill}"/>"#, w.max(0.0))
}

fn line(x1: f64, y1: f64, x2: f64, y2: f64, stroke: &str, w: f64) -> String {
    format!(r#"<line x1="{x1:.1}" y1="{y1:.1}" x2="{x2:.1}" y2="{y2:.1}" stroke="{stroke}" stroke-width="{w}"/>"#)
}

fn svg(w: f64, h: f64, body: &[String]) -> String {
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="100%" role="img">{}</svg>"#, body.concat())
}

/// one result file of `lpa-wgs-validate`: copy-number lines by tool, split line, genotype counts
struct Res {
    cn: HashMap<String, HashMap<String, String>>,
    split: HashMap<String, String>,
    /// (variant, tool, kind) -> count
    gt: HashMap<(String, String, String), i64>,
}

impl Res {
    fn load(path: &str) -> Res {
        let mut r = Res { cn: HashMap::new(), split: HashMap::new(), gt: HashMap::new() };
        for l in read(path).lines().filter(|l| !l.starts_with('#')) {
            let c: Vec<&str> = l.split('\t').collect();
            // "name value" fields; the value is the last word
            let kv = |f: &[&str]| -> HashMap<String, String> {
                f.iter().filter_map(|x| x.rsplit_once(' ').map(|(k, v)| (k.to_string(), v.to_string()))).collect()
            };
            if c[0] == "genotype" {
                *r.gt.entry((c[1].into(), c[2].into(), c[3].into())).or_default() += c[4].parse::<i64>().unwrap();
            } else if c[0] == "lpa-wgs allele split" {
                let mut m = kv(&c[2..]);
                m.insert("split".into(), c[1].split(' ').next().unwrap().into());
                r.split = m;
            } else if let Some(t) = c[0].strip_suffix(" KIV-2") {
                r.cn.insert(t.into(), kv(&c[1..]));
            }
        }
        r
    }
    fn g(&self, tool: &str, k: &str) -> String {
        self.cn.get(tool).and_then(|m| m.get(k)).cloned().unwrap_or_else(|| panic!("no {tool} {k}"))
    }
    fn gt_sum(&self, tool: &str, kind: &str) -> i64 {
        self.gt.iter().filter(|((_, t, k), _)| t == tool && k.starts_with(kind)).map(|(_, n)| n).sum()
    }
}

/// per-sample points of `lpa-wgs-validate --points`: truth, lpa-wgs, KILDA
fn points(path: &str) -> Vec<(f64, f64, Option<f64>)> {
    read(path)
        .lines()
        .skip(1)
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            (c[1].parse().unwrap(), c[2].parse().unwrap(), c[5].parse().ok())
        })
        .collect()
}

/// text size of figure 1: 1260 units are 510 pt wide in the printed report, so 16.6 units are 6.7 pt,
/// as large as the smallest text of the other figures (10 of 760 units); tests/ablauf.rs checks
/// that the English text fits its box at this size
const SCHEMA_PX: f64 = 16.6;

/// figure 1: the function figure, from the schema data of docs/ablauf.html, English labels
fn fig_schema() -> String {
    let a = ABLAUF.find("id=\"schema-data\">").unwrap() + "id=\"schema-data\">".len();
    let b = a + ABLAUF[a..].find("</script>").unwrap();
    let d: Value = serde_json::from_str(&ABLAUF[a..b]).unwrap();
    let mut o = vec![format!(r#"<defs><marker id="ar" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path d="M0 0L10 5L0 10z" fill="{INK}"/></marker></defs>"#)];
    for l in d["lanes"].as_array().unwrap() {
        let y = l["y"].as_f64().unwrap();
        o.push(text(20.0, y, l["label_en"].as_str().unwrap(), SCHEMA_PX, "start", GOLD, 500));
        o.push(line(20.0, y + 8.0, 1250.0, y + 8.0, LINE, 1.0));
    }
    let mut boxes: HashMap<String, (f64, f64, f64, f64)> = HashMap::new();
    for bx in d["boxes"].as_array().unwrap() {
        let f = |k: &str| bx[k].as_f64().unwrap();
        let (x, y, w, h) = (f("x"), f("y"), f("w"), f("h"));
        boxes.insert(bx["id"].as_str().unwrap().into(), (x, y, w, h));
        let kind = bx["kind"].as_str().unwrap();
        let gold = kind == "data" || kind == "core";
        let dash = if kind == "out" { r#" stroke-dasharray="4 3""# } else { "" };
        o.push(format!(r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="5" fill="none" stroke="{}" stroke-width="{}"{dash}/>"#, if gold { GOLD } else { INK }, if gold { 2.0 } else { 1.2 }));
        o.push(text(x + 8.0, y + 24.0, bx["title_en"].as_str().unwrap(), SCHEMA_PX, "start", INK, 500));
        for (i, l) in bx["lines_en"].as_array().unwrap().iter().enumerate() {
            o.push(text(x + 8.0, y + 44.0 + i as f64 * 20.0, l.as_str().unwrap(), SCHEMA_PX, "start", SUB, 400));
        }
    }
    // the same routing as the drawing script and tests/ablauf.rs
    for ar in d["arrows"].as_array().unwrap() {
        let (ax, ay, aw, ah) = boxes[ar["from"].as_str().unwrap()];
        let (cx, cy, cw, ch) = boxes[ar["to"].as_str().unwrap()];
        let (x1, y1, x2, y2) = if ar["route"] == "h" {
            let y = (ay.max(cy) + (ay + ah).min(cy + ch)) / 2.0;
            if cx >= ax + aw { (ax + aw, y, cx, y) } else { (ax, y, cx + cw, y) }
        } else {
            let x = (ax.max(cx) + (ax + aw).min(cx + cw)) / 2.0;
            if cy >= ay + ah { (x, ay + ah, x, cy) } else { (x, ay, x, cy + ch) }
        };
        o.push(format!(r#"<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{INK}" stroke-width="1.2" marker-end="url(#ar)"/>"#));
    }
    let h = boxes.values().map(|b| b.1 + b.3).fold(0.0, f64::max) + 16.0;
    svg(1260.0, h, &o)
}

/// figure 2: estimate against truth per sample, lpa-wgs and KILDA side by side, same axes
fn fig_scatter(p: &[(f64, f64, Option<f64>)], title: &str) -> String {
    let (w, h, top, side, gap) = (760.0, 380.0, 40.0, 300.0, 80.0);
    let hi = p.iter().flat_map(|x| [x.0, x.1, x.2.unwrap_or(0.0)]).fold(0.0, f64::max);
    let max = ((hi / 10.0).ceil() * 10.0).max(10.0);
    let mut o = vec![text(0.0, 14.0, title, 12.0, "start", INK, 500)];
    for (j, (name, c)) in [("lpa-wgs", GOLD), ("KILDA", GREY)].iter().enumerate() {
        let x0 = 50.0 + j as f64 * (side + gap);
        let (y0, sx) = (top + side, side / max);
        o.push(text(x0, top - 8.0, name, 11.0, "start", INK, 500));
        o.push(line(x0, top, x0, y0, LINE, 1.0));
        o.push(line(x0, y0, x0 + side, y0, LINE, 1.0));
        // the line estimate = truth
        o.push(format!(r#"<line x1="{x0:.1}" y1="{y0:.1}" x2="{:.1}" y2="{top:.1}" stroke="{SUB}" stroke-width="0.8" stroke-dasharray="3 3"/>"#, x0 + side));
        let mut t = 0.0;
        while t <= max + 1e-9 {
            o.push(text(x0 + t * sx, y0 + 14.0, &format!("{t:.0}"), 10.0, "middle", SUB, 400));
            o.push(text(x0 - 6.0, y0 - t * sx + 3.0, &format!("{t:.0}"), 10.0, "end", SUB, 400));
            t += 10.0;
        }
        o.push(text(x0 + side / 2.0, y0 + 30.0, "KIV-2 copies, truth (both haplotypes)", 10.0, "middle", SUB, 400));
        for &(tr, ours, ki) in p {
            let v = if j == 0 { Some(ours) } else { ki };
            if let Some(v) = v {
                o.push(format!(r#"<circle cx="{:.1}" cy="{:.1}" r="2.4" fill="{c}" fill-opacity="0.75"/>"#, x0 + tr * sx, y0 - v * sx));
            }
        }
    }
    o.push(format!(r#"<text x="12" y="{:.1}" transform="rotate(-90 12 {:.1})" text-anchor="middle" fill="{SUB}" style="font-family:{FONT};font-size:10px;">KIV-2 copies, estimate from the reads</text>"#, top + side / 2.0, top + side / 2.0));
    svg(w, h, &o)
}

/// figure 4: mean absolute error by depth, lpa-wgs and KILDA, check samples
/// with the 95 % interval of each mean (1.96 standard errors over the samples)
fn fig_depth(rows: &[(String, [(f64, f64); 2])], title: &str) -> String {
    let (w, top, rh) = (760.0, 34.0, 30.0);
    let h = top + rh * rows.len() as f64 + 62.0;
    let mut o = vec![text(0.0, 14.0, title, 12.0, "start", INK, 500)];
    let max = rows.iter().flat_map(|r| r.1.iter().map(|(m, h)| m + h)).fold(0.0, f64::max).ceil().max(1.0);
    let (x0, pw) = (60.0, 600.0);
    for (i, (lab, [a, b])) in rows.iter().enumerate() {
        let y = top + rh * i as f64;
        o.push(text(x0 - 8.0, y + 15.0, lab, 10.5, "end", INK, 400));
        for (k, ((v, half), c)) in [(*a, GOLD), (*b, GREY)].iter().enumerate() {
            let yy = y + 2.0 + k as f64 * 12.0;
            o.push(rect(x0, yy, pw * v / max, 10.0, c));
            let (lo, hi) = (x0 + pw * (v - half) / max, x0 + pw * (v + half) / max);
            o.push(line(lo, yy + 5.0, hi, yy + 5.0, INK, 1.0));
            o.push(line(lo, yy + 2.0, lo, yy + 8.0, INK, 1.0));
            o.push(line(hi, yy + 2.0, hi, yy + 8.0, INK, 1.0));
            o.push(text(hi + 5.0, yy + 9.0, &format!("{v:.2}"), 10.0, "start", SUB, 400));
        }
    }
    let yb = top + rh * rows.len() as f64;
    o.push(line(x0, top - 4.0, x0, yb, LINE, 1.0));
    // the axis of the bars: line, a tick at every whole copy, title with the quantity
    o.push(line(x0, yb, x0 + pw, yb, LINE, 1.0));
    let mut t = 0.0;
    while t <= max + 1e-9 {
        o.push(line(x0 + pw * t / max, yb, x0 + pw * t / max, yb + 4.0, LINE, 1.0));
        o.push(text(x0 + pw * t / max, yb + 15.0, &format!("{t:.0}"), 10.0, "middle", SUB, 400));
        t += 1.0;
    }
    o.push(text(x0 + pw / 2.0, yb + 31.0, "mean absolute error, KIV-2 copies", 10.0, "middle", SUB, 400));
    let ly = h - 8.0;
    o.push(rect(x0, ly - 8.0, 10.0, 8.0, GOLD));
    o.push(text(x0 + 15.0, ly, "lpa-wgs", 10.0, "start", INK, 400));
    o.push(rect(x0 + 90.0, ly - 8.0, 10.0, 8.0, GREY));
    o.push(text(x0 + 105.0, ly, "KILDA", 10.0, "start", INK, 400));
    o.push(text(x0 + 160.0, ly, "bar: mean, line: 95 % interval of the mean", 10.0, "start", SUB, 400));
    svg(w, h, &o)
}

/// mean absolute error of one tool over the per-sample points and the half width of its 95 %
/// interval (1.96 standard errors); `want` is the mean of the result table, which must be the same
fn mae_ci(p: &[(f64, f64, Option<f64>)], kilda: bool, want: &str) -> (f64, f64) {
    let e: Vec<f64> = p.iter().filter_map(|(t, a, k)| if kilda { k.map(|k| (k - t).abs()) } else { Some((a - t).abs()) }).collect();
    let n = e.len() as f64;
    let m = e.iter().sum::<f64>() / n;
    let sd = (e.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0)).sqrt();
    assert_eq!(format!("{m:.2}"), want, "points and result table disagree");
    (m, 1.96 * sd / n.sqrt())
}

/// figure 3: box plots of the error (estimate - truth) per sample set, lpa-wgs and KILDA: box 25-75 %,
/// line at the median, whiskers 5-95 %, samples outside as dots
fn fig_box(sets: &[(&str, &[(f64, f64, Option<f64>)])], title: &str) -> String {
    let (w, top, rh) = (760.0, 34.0, 44.0);
    let h = top + rh * sets.len() as f64 + 56.0;
    let (x0, pw) = (150.0, 580.0);
    let errs = |pts: &[(f64, f64, Option<f64>)], kilda: bool| -> Vec<f64> {
        let mut e: Vec<f64> = pts.iter().filter_map(|(t, a, k)| if kilda { k.map(|k| k - t) } else { Some(a - t) }).collect();
        e.sort_by(|a, b| a.total_cmp(b));
        e
    };
    let all: Vec<f64> = sets.iter().flat_map(|(_, p)| [errs(p, false), errs(p, true)].concat()).collect();
    let lo = all.iter().cloned().fold(0.0, f64::min).floor();
    let hi = all.iter().cloned().fold(0.0, f64::max).ceil();
    let x = |v: f64| x0 + (v - lo) / (hi - lo) * pw;
    let mut o = vec![text(0.0, 14.0, title, 12.0, "start", INK, 500)];
    let yb = top + rh * sets.len() as f64;
    let step = if hi - lo > 24.0 { 4.0 } else { 2.0 };
    let mut v = (lo / step).ceil() * step;
    while v <= hi {
        o.push(line(x(v), top - 4.0, x(v), yb, LINE, if v == 0.0 { 1.4 } else { 0.6 }));
        o.push(text(x(v), yb + 14.0, &format!("{v:.0}"), 10.0, "middle", SUB, 400));
        v += step;
    }
    for (i, (lab, pts)) in sets.iter().enumerate() {
        let y = top + rh * i as f64;
        o.push(text(x0 - 12.0, y + 17.0, lab, 10.5, "end", INK, 400));
        o.push(text(x0 - 12.0, y + 30.0, &format!("n = {}", pts.len()), 10.0, "end", SUB, 400));
        for (k, c) in [GOLD, GREY].iter().enumerate() {
            let e = errs(pts, k == 1);
            if e.is_empty() {
                continue;
            }
            let [p5, q1, md, q3, p95] = lpawgs::details::tukey(&e);
            let cy = y + 10.0 + k as f64 * 18.0;
            o.push(line(x(p5), cy, x(p95), cy, c, 1.2));
            o.push(line(x(p5), cy - 4.0, x(p5), cy + 4.0, c, 1.2));
            o.push(line(x(p95), cy - 4.0, x(p95), cy + 4.0, c, 1.2));
            o.push(format!(r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="12" fill="{c}" fill-opacity="0.35" stroke="{c}" stroke-width="1.2"/>"#, x(q1), cy - 6.0, (x(q3) - x(q1)).max(1.0)));
            o.push(line(x(md), cy - 6.0, x(md), cy + 6.0, INK, 1.8));
            for v in e.iter().filter(|v| **v < p5 || **v > p95) {
                o.push(format!(r#"<circle cx="{:.1}" cy="{cy:.1}" r="1.8" fill="{c}" fill-opacity="0.75"/>"#, x(*v)));
            }
        }
    }
    let ly = h - 8.0;
    o.push(text(x0 + pw / 2.0, yb + 30.0, "estimate - truth, KIV-2 copies", 10.0, "middle", SUB, 400));
    o.push(rect(x0, ly - 8.0, 10.0, 8.0, GOLD));
    o.push(text(x0 + 15.0, ly, "lpa-wgs", 10.0, "start", INK, 400));
    o.push(rect(x0 + 90.0, ly - 8.0, 10.0, 8.0, GREY));
    o.push(text(x0 + 105.0, ly, "KILDA", 10.0, "start", INK, 400));
    o.push(text(x0 + 170.0, ly, "box 25-75 %, line median, whiskers within 1.5 x box, dots beyond", 10.0, "start", SUB, 400));
    svg(w, h, &o)
}

fn cell(s: &str) -> String {
    format!("[{}]", s.replace('[', "\\[").replace(']', "\\]"))
}

/// table 1: copy number and genotypes per set and tool
fn cn_table(sets: &[(&str, &Res)]) -> String {
    let mut c: Vec<String> = ["Set", "Tool", "Samples", "Mean abs. error", "Median error", "Within 1", "Within 2", "Interval covers"].iter().map(|s| format!("[*{s}*]")).collect();
    for (name, r) in sets {
        for (tool, lab) in [("lpa-wgs", "lpa-wgs"), ("KILDA", "KILDA")] {
            if !r.cn.contains_key(tool) {
                continue;
            }
            c.push(cell(name));
            c.push(cell(lab));
            for k in ["n", "MAE", "median error", "within 1", "within 2"] {
                c.push(cell(&r.g(tool, k)));
            }
            c.push(cell(&r.cn[tool].get("CI95 covers").cloned().unwrap_or("–".into())));
        }
    }
    format!("table(columns: 8, align: (left, left, right, right, right, right, right, right), {})", c.join(", "))
}

/// [@a, @b] -> [1, 2] in order of first citation; the numbered list replaces «refs»
fn cite(page: &str) -> String {
    let mut order: Vec<String> = vec![];
    let mut out = String::new();
    let mut rest = page;
    while let Some(i) = rest.find("[@") {
        let j = rest[i..].find(']').expect("unclosed citation") + i;
        out.push_str(&rest[..i]);
        let nums: Vec<String> = rest[i + 1..j]
            .split(',')
            .map(|k| {
                let k = k.trim().trim_start_matches('@').to_string();
                assert!(REFS.iter().any(|r| r.0 == k), "unknown reference {k}");
                if !order.contains(&k) {
                    order.push(k.clone());
                }
                (order.iter().position(|x| *x == k).unwrap() + 1).to_string()
            })
            .collect();
        out.push_str(&format!("[{}]", nums.join(", ")));
        rest = &rest[j + 1..];
    }
    out.push_str(rest);
    for r in REFS {
        assert!(order.iter().any(|k| k == r.0), "reference {} is never cited", r.0);
    }
    let list: Vec<String> = order.iter().map(|k| format!("+ {}", REFS.iter().find(|r| r.0 == k).unwrap().1.replace('*', "\\*"))).collect();
    out.replace("«refs»", &format!("#set text(size: 7.4pt)\n#set enum(numbering: \"1.\")\n{}", list.join("\n")))
}

fn fill(tpl: &str, v: &HashMap<String, String>) -> String {
    let mut out = String::new();
    let mut rest = tpl;
    while let Some(i) = rest.find('«') {
        out.push_str(&rest[..i]);
        let j = rest[i..].find('»').expect("unclosed «") + i;
        let k = &rest[i + '«'.len_utf8()..j];
        if k == "refs" {
            out.push_str("«refs»");
        } else {
            out.push_str(v.get(k).unwrap_or_else(|| panic!("no value for «{k}»")));
        }
        rest = &rest[j + '»'.len_utf8()..];
    }
    out.push_str(rest);
    out
}

fn set_values(v: &mut HashMap<String, String>, p: &str, r: &Res) {
    let mut put = |k: &str, s: String| {
        v.insert(format!("{p}_{k}"), s);
    };
    put("n", r.g("lpa-wgs", "n"));
    put("mae", r.g("lpa-wgs", "MAE"));
    put("med", r.g("lpa-wgs", "median error"));
    put("w1", r.g("lpa-wgs", "within 1"));
    put("w2", r.g("lpa-wgs", "within 2"));
    put("max", r.g("lpa-wgs", "max"));
    put("ci", r.g("lpa-wgs", "CI95 covers").split('/').next().unwrap().to_string());
    if r.cn.contains_key("KILDA") {
        put("k_mae", r.g("KILDA", "MAE"));
        put("k_med", r.g("KILDA", "median error"));
        put("k_w1", r.g("KILDA", "within 1"));
        put("k_wrong", r.gt_sum("KILDA", "wrong").to_string());
        put("k_gt", (r.gt_sum("KILDA", "right") + r.gt_sum("KILDA", "wrong")).to_string());
    }
    if !r.split.is_empty() {
        put("split", r.split["split"].clone());
        put("split_mae", r.split["smaller allele MAE"].clone());
        put("split_w2", r.split["within 2"].clone());
    }
    put("gt_right", r.gt_sum("lpa-wgs", "right").to_string());
    put("gt_wrong", r.gt_sum("lpa-wgs", "wrong").to_string());
    put("gt_unc", r.gt_sum("lpa-wgs", "uncertain").to_string());
    put("gt_n", (r.gt_sum("lpa-wgs", "right") + r.gt_sum("lpa-wgs", "wrong") + r.gt_sum("lpa-wgs", "uncertain")).to_string());
}

struct Data {
    v: HashMap<String, String>,
    check_points: Vec<(f64, f64, Option<f64>)>,
    dev_points: Vec<(f64, f64, Option<f64>)>,
    unseen_points: Vec<(f64, f64, Option<f64>)>,
    /// the unseen samples again with this version
    again_points: Vec<(f64, f64, Option<f64>)>,
    depth: Vec<(String, [(f64, f64); 2])>,
}

fn values(res: &str, version: &str, date: &str, doi: &str, fin: bool) -> Data {
    let mut v: HashMap<String, String> = HashMap::new();
    v.insert("title".into(), TITLE.into());
    v.insert("version".into(), version.into());
    v.insert("date".into(), date.into());
    v.insert("doi".into(), if doi.is_empty() { "assigned at the first release".into() } else { doi.into() });
    let dev = Res::load(&format!("{res}/dev.txt"));
    let chk = Res::load(&format!("{res}/check.txt"));
    set_values(&mut v, "dev", &dev);
    set_values(&mut v, "chk", &chk);
    let mut tab: Vec<(&str, &Res)> = vec![("Development", &dev), ("Check", &chk)];
    // lower depth: the same pseudo-random pairs for both tools
    let row = |lab: &str, r: &Res, pts: &str| {
        let p = points(pts);
        (lab.to_string(), [mae_ci(&p, false, &r.g("lpa-wgs", "MAE")), mae_ci(&p, true, &r.g("KILDA", "MAE"))])
    };
    let mut depth = vec![row("30x", &chk, &format!("{res}/check_points.tsv"))];
    for x in ["15", "10", "5"] {
        let r = Res::load(&format!("{res}/depth/{x}x_check.txt"));
        set_values(&mut v, &format!("x{x}"), &r);
        depth.push(row(&format!("{x}x"), &r, &format!("{res}/depth/{x}x_check_points.tsv")));
    }
    let g37 = Res::load(&format!("{res}/grch37.txt"));
    set_values(&mut v, "g37", &g37);
    // the parts measured later: unseen set, whole genomes, run time
    let unseen = std::path::Path::new(&format!("{res}/unseen.txt")).exists();
    let un = if unseen { Some(Res::load(&format!("{res}/unseen.txt"))) } else { None };
    if let Some(u) = &un {
        set_values(&mut v, "un", u);
        v.insert(
            "unseen_par".into(),
            format!(
                "On the {} unseen HGSVC samples, measured once with the frozen version 0.1.0, which counted with all KIV-2 31-mers, the mean absolute error was {} copies (KILDA {}), {} of {} were within one copy and the 95 % interval covered the truth in {} of {}. {} of {} genotypes were right, {} uncertain and {} wrong.",
                v["un_n"], v["un_mae"], v["un_k_mae"], v["un_w1"], v["un_n"], v["un_ci"], v["un_n"], v["un_gt_right"], v["un_gt_n"], v["un_gt_unc"], v["un_gt_wrong"]
            ),
        );
        // the same samples with this version: no longer unseen, the core 31-mers were chosen later
        // (on the development samples alone)
        let again = format!("{res}/unseen_again.txt");
        if std::path::Path::new(&again).exists() {
            set_values(&mut v, "ua", &Res::load(&again));
            let add = format!(
                " With the core 31-mers, which were chosen later on the development samples alone, the same {} samples, no longer unseen, gave {} copies, {} within one copy and an interval that covered the truth in {} of {}.",
                v["ua_n"], v["ua_mae"], v["ua_w1"], v["ua_ci"], v["ua_n"]
            );
            v.get_mut("unseen_par").unwrap().push_str(&add);
        }
        let sum = format!(" On {} unseen samples, measured once with the frozen version 0.1.0, it was {} copies (KILDA {}).", v["un_n"], v["un_mae"], v["un_k_mae"]);
        v.insert("unseen_sum".into(), sum);
        let hl = format!("\n- On {} unseen genomes, measured once with version 0.1.0: mean error {} copies against {} for KILDA, {} wrong genotypes.", v["un_n"], v["un_mae"], v["un_k_mae"], v["un_gt_wrong"]);
        v.insert("unseen_hl".into(), hl);
    } else {
        v.insert("unseen_sum".into(), String::new());
        v.insert("unseen_hl".into(), String::new());
        assert!(!fin, "--final: validation/results/unseen.txt is missing");
        v.insert("unseen_par".into(), "_Draft: the unseen set is measured once after the version is frozen; its numbers are not in this draft._".into());
    }
    let wg = format!("{res}/wholegenome.txt");
    if std::path::Path::new(&wg).exists() {
        let r = Res::load(&wg);
        set_values(&mut v, "wg", &r);
        v.insert("wg_par".into(), format!("On all reads of {} whole-genome CRAM files the mean absolute error was {} copies (KILDA {}).", v["wg_n"], v["wg_mae"], v.get("wg_k_mae").cloned().unwrap_or("not measured".into())));
    } else {
        assert!(!fin, "--final: validation/results/wholegenome.txt is missing");
        v.insert("wg_par".into(), "_Draft: the whole-genome table is not in this draft._".into());
    }
    let tm = format!("{res}/timing/timing.txt");
    if std::path::Path::new(&tm).exists() {
        v.insert("timing_par".into(), read(&tm).trim().to_string());
    } else {
        assert!(!fin, "--final: validation/results/timing/timing.txt is missing");
        v.insert("timing_par".into(), "_Draft: run time and memory against KILDA are measured on one computer without other load; the numbers are not in this draft._".into());
    }
    if let Some(u) = &un {
        tab.push(("Unseen", u));
    }
    v.insert("table_cn".into(), cn_table(&tab));
    let check_points = points(&format!("{res}/check_points.tsv"));
    let dev_points = points(&format!("{res}/dev_points.tsv"));
    // a draft before the unseen set is measured has no unseen points: the box plot then has no such row
    let unseen_points = if unseen { points(&format!("{res}/unseen_points.tsv")) } else { vec![] };
    let again = format!("{res}/unseen_again_points.tsv");
    let again_points = if std::path::Path::new(&again).exists() { points(&again) } else { vec![] };
    Data { v, check_points, dev_points, unseen_points, again_points, depth }
}

pub fn main(a: &[&str]) {
    let (mut version, mut date, mut doi, mut typ, mut html, mut fin) = (env!("CARGO_PKG_VERSION").to_string(), "December 2026".to_string(), "10.5281/zenodo.24794404".to_string(), None, None, false);
    let mut i = 0;
    while i < a.len() {
        if a[i] == "--final" {
            fin = true;
            i += 1;
            continue;
        }
        let v = a.get(i + 1).map(|s| s.to_string()).unwrap_or_else(|| panic!("{} needs a value", a[i]));
        match a[i] {
            "--version" => version = v,
            "--date" => date = v,
            "--doi" => doi = v,
            "--typ" => typ = Some(v),
            "--html" => html = Some(v),
            o => panic!("unknown option {o}"),
        }
        i += 2;
    }
    assert!(!fin || !doi.is_empty(), "--final needs --doi");
    let res = std::env::var("LPA_RESULTS").unwrap_or_else(|_| format!("{}/validation/results", env!("CARGO_MANIFEST_DIR")));
    let d = values(&res, &version, &date, &doi, fin);
    let src = cite(&fill(MAIN, &d.v));
    if let Some(p) = typ {
        std::fs::write(&p, &src).expect("write .typ");
    }
    let n = d.check_points.len();
    let figs = vec![
        ("fig1.svg".to_string(), fig_schema().into_bytes()),
        ("fig2.svg".to_string(), fig_scatter(&d.check_points, &format!("KIV-2 copies, estimate against truth, {n} check samples (30x)")).into_bytes()),
        ("fig4.svg".to_string(), fig_depth(&d.depth, &format!("Error by sequencing depth, {n} check samples")).into_bytes()),
        ("fig3.svg".to_string(), fig_box(&[("development", &d.dev_points[..]), ("check", &d.check_points[..]), ("unseen (0.1.0)", &d.unseen_points[..]), ("same, again", &d.again_points[..])].into_iter().filter(|(_, p)| !p.is_empty()).collect::<Vec<_>>(), "Error of the KIV-2 copy number per sample (30x)").into_bytes()),
    ];
    let (pdf, pages) = pdf_bytes(&src, &figs);
    if let Some(p) = html {
        std::fs::write(&p, html_page(&d.v["title"], &version, &pages, &figs)).expect("write .html");
    }
    use std::io::Write;
    std::io::stdout().write_all(&pdf).unwrap();
}

#[cfg(feature = "paper")]
fn pdf_bytes(src: &str, figs: &[(String, Vec<u8>)]) -> (Vec<u8>, Vec<String>) {
    crate::typ::pdf(src, figs, (2026, 12, 3))
}

/// IBM Plex Mono for the HTML version (Latin subset, the same files as the result page): Typst keeps
/// every figure as an SVG image with live text, and an SVG image may use only fonts it carries itself
const FONT400: &[u8] = include_bytes!("../../fonts/plex-mono-400.woff2");
const FONT500: &[u8] = include_bytes!("../../fonts/plex-mono-500.woff2");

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

fn font_face() -> String {
    [(400, FONT400), (500, FONT500)]
        .iter()
        .map(|(w, f)| format!("@font-face{{font-family:'IBM Plex Mono';font-weight:{w};font-style:normal;src:url(data:font/woff2;base64,{}) format('woff2')}}", b64(f)))
        .collect()
}

/// the HTML version: the same pages as the PDF, one SVG per page, so that both show the same text;
/// every figure gets the fonts inside its own SVG, the page text is drawn as outlines by Typst
fn html_page(title: &str, version: &str, pages: &[String], figs: &[(String, Vec<u8>)]) -> String {
    let ff = font_face();
    let mut h = format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{title}</title>\n<meta name=\"description\" content=\"lpa-wgs software report, version {version}. Peter Jungwirth, PJ Labs.\">\n<style>{ff}body{{margin:0;background:#e8e6dc;font-family:'IBM Plex Mono',monospace}}header{{max-width:860px;margin:0 auto;padding:16px;font-size:13px;color:#141413}}header a{{color:#8a6d00}}.page{{max-width:860px;margin:0 auto 24px;background:#fff;box-shadow:0 1px 4px rgba(0,0,0,.2)}}.page svg{{display:block;width:100%;height:auto}}@media print{{header{{display:none}}.page{{box-shadow:none;margin:0;break-after:page}}}}</style>\n</head>\n<body>\n<header>{title} · version {version} · <a href=\"lpa-wgs-report.pdf\">PDF</a></header>\n"
    );
    // the figures as Typst embedded them, and the same figures with the fonts
    let swap: Vec<(String, String)> = figs
        .iter()
        .map(|(n, f)| {
            let s = String::from_utf8(f.clone()).expect("figure is UTF-8");
            let i = s.find('>').unwrap_or_else(|| panic!("{n}: no <svg> tag")) + 1;
            (b64(f), b64(format!("{}<style>{ff}</style>{}", &s[..i], &s[i..]).as_bytes()))
        })
        .collect();
    let mut seen = vec![false; swap.len()];
    for p in pages {
        // drop the XML declaration of each page; the SVG goes inline
        let mut p = p.find("<svg").map_or(p.as_str(), |i| &p[i..]).to_string();
        for (k, (a, b)) in swap.iter().enumerate() {
            if p.contains(a.as_str()) {
                p = p.replace(a.as_str(), b);
                seen[k] = true;
            }
        }
        h.push_str("<div class=\"page\">");
        h.push_str(&p);
        h.push_str("</div>\n");
    }
    for (k, s) in seen.iter().enumerate() {
        assert!(*s, "{} not found in the pages of the HTML version", figs[k].0);
    }
    h.push_str("</body>\n</html>\n");
    h
}

#[cfg(not(feature = "paper"))]
fn pdf_bytes(_: &str, _: &[(String, Vec<u8>)]) -> (Vec<u8>, Vec<String>) {
    eprintln!("the report needs the Typst feature: cargo build --release --features paper");
    std::process::exit(2)
}
