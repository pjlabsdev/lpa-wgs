//! `PREFIX.report.json`: the report part of a run (schema `genome.report.v1`). It holds the
//! presentation of the result, derived only from `PREFIX.json` (and, when it is there, the header of
//! the run log): head, key findings, result tables and a chart as data, run quality, method,
//! validation, limits and references. Texts are message keys with arguments; the messages in German
//! and English (Fluent syntax) travel in the part, so either language can be set without a new run.
//! The overall report of Genome assembles such parts and computes nothing itself.
use serde_json::{Map, Value, json};

pub const SCHEMA: &str = "genome.report.v1";
pub const REPO: &str = "https://github.com/pjlabsdev/lpa-wgs";
/// concept DOI on Zenodo (all versions)
pub const DOI: &str = "10.5281/zenodo.24794404";

/// validation of this version on assembly truth; a test compares the numbers with
/// validation/results/<id>.txt (written by lpa-wgs-validate)
pub struct Val {
    pub id: &'static str,
    pub samples: u64,
    pub mae: &'static str,
    pub within1: u64,
    pub within2: u64,
    pub ci_cover: u64,
    pub kilda_mae: &'static str,
    pub split: u64,
    pub split_mae: &'static str,
    pub gt_right: u64,
    pub gt_known: u64,
}
pub const VALIDATION: [Val; 2] = [
    Val { id: "dev", samples: 78, mae: "0.64", within1: 62, within2: 76, ci_cover: 77, kilda_mae: "3.59", split: 40, split_mae: "0.94", gt_right: 234, gt_known: 234 },
    Val { id: "check", samples: 145, mae: "0.57", within1: 124, within2: 142, ci_cover: 144, kilda_mae: "3.44", split: 63, split_mae: "0.88", gt_right: 434, gt_known: 434 },
];

/// lowest single-copy depth (31-mers) at which the method is validated: the lowest sample of the
/// 5x set in validation/results/depth (3.96; 223 samples, mean error 1.17 copies, interval covers all)
pub const MIN_DEPTH: f64 = 4.0;
/// KIV repeats of apo(a) besides KIV-2: KIV-1 and KIV-3 to KIV-10
pub const OTHER_KIV: f64 = 9.0;
/// small apo(a) isoforms (at most 22 kringle IV repeats) go with high Lp(a) (Kronenberg 2022)
pub const SMALL_ISOFORM: f64 = 22.0;

/// (key, German, English); `{ $name }` is an argument
const MSG: &[(&str, &str, &str)] = &[
    ("title", "LPA aus dem Genom: KIV-2-Kopien und Lp(a)-Varianten", "LPA from the genome: KIV-2 copies and Lp(a) variants"),
    ("ruo", "Nur für Forschung (RUO). Kein Medizinprodukt. Der Lp(a)-Wert im Blut wird damit nicht gemessen; vor jeder medizinischen Entscheidung ist eine Laborbestimmung nötig.", "Research use only (RUO). Not a medical device. It does not measure the Lp(a) level in the blood; any medical decision needs a laboratory measurement."),
    ("sec-findings", "Kernaussagen", "Key findings"),
    ("sec-results", "Ergebnisse", "Results"),
    ("sec-quality", "Qualität des Laufs", "Run quality"),
    ("sec-method", "Methode", "Method"),
    ("sec-validation", "Validierungsstand", "Validation"),
    ("sec-limits", "Grenzen", "Limits"),
    ("sec-references", "Literatur", "References"),
    ("kiv2-total", "KIV-2-Kopien beider Chromosomen zusammen: { $copies } (95 %: { $low } bis { $high })", "KIV-2 copies of both chromosomes together: { $copies } (95 %: { $low } to { $high })"),
    ("kiv2-alleles", "Aufteilung auf die Chromosomen: etwa { $smaller } und { $larger } KIV-2-Kopien; das kleinere Allel entspricht einer Isoform von etwa { $kiv } Kringel-IV-Einheiten", "Split between the chromosomes: about { $smaller } and { $larger } KIV-2 copies; the smaller allele corresponds to an isoform of about { $kiv } kringle IV repeats"),
    ("kiv2-small", "Das kleinere Allel liegt im Bereich kleiner Isoformen (höchstens 22 Kringel IV), die meist mit hohem Lp(a) einhergehen", "The smaller allele lies in the range of small isoforms (at most 22 kringle IV), which mostly go with high Lp(a)"),
    ("kiv2-nosplit", "Aufteilung auf die beiden Chromosomen nicht bestimmbar: die Reads zeigen keine zwei getrennten Allele", "Split between the two chromosomes not determinable: the reads show no two separate alleles"),
    ("variant", "{ $id } ({ $effect }): { $call }", "{ $id } ({ $effect }): { $call }"),
    ("call-0", "nicht vorhanden (0/0)", "absent (0/0)"),
    ("call-1", "einmal vorhanden (0/1)", "present once (0/1)"),
    ("call-2", "zweimal vorhanden (1/1)", "present twice (1/1)"),
    ("call-u", "unsicher", "uncertain"),
    ("eff-raise", "erhöht Lp(a)", "raises Lp(a)"),
    ("eff-null", "Spleißstelle, Nullallel, senkt Lp(a)", "splice site, null allele, lowers Lp(a)"),
    ("col-variant", "Variante", "Variant"),
    ("col-pos", "Position GRCh38", "Position GRCh38"),
    ("col-change", "Änderung", "Change"),
    ("col-call", "Genotyp", "Genotype"),
    ("col-ref", "Reads Referenz", "Reads reference"),
    ("col-alt", "Reads Variante", "Reads variant"),
    ("col-gq", "Qualität", "Quality"),
    ("col-what", "Größe", "Quantity"),
    ("col-value", "Wert", "Value"),
    ("table-kiv2", "KIV-2-Kopienzahl", "KIV-2 copy number"),
    ("table-variants", "Varianten im LPA-Gen", "Variants in the LPA gene"),
    ("row-total", "KIV-2-Kopien (beide Chromosomen)", "KIV-2 copies (both chromosomes)"),
    ("row-low", "untere Grenze 95 %", "lower bound 95 %"),
    ("row-high", "obere Grenze 95 %", "upper bound 95 %"),
    ("row-smaller", "kleineres Allel", "smaller allele"),
    ("row-larger", "größeres Allel", "larger allele"),
    ("chart-kiv2", "KIV-2-Kopien mit 95-%-Intervall", "KIV-2 copies with 95 % interval"),
    ("chart-copies", "Kopien", "Copies"),
    ("qc-depth", "Tiefe im Einzelkopie-Teil von LPA (31-mere)", "Depth in the single-copy part of LPA (31-mers)"),
    ("qc-depth-req", "Bezug für zwei Kopien; mindestens 4 (etwa 5x), darunter ist das Verfahren nicht geprüft", "reference for two copies; at least 4 (about 5x), the method is not validated below"),
    ("qc-cv", "Schwankung der Tiefe zwischen 10-kb-Blöcken", "Depth variation between 10 kb blocks"),
    ("qc-cv-req", "höchstens 0,10; sie bestimmt die Breite des Intervalls", "at most 0.10; it sets the width of the interval"),
    ("qc-gt", "Alle Varianten sicher bestimmt", "Every variant called with certainty"),
    ("qc-gt-req", "Qualität mindestens 20", "quality at least 20"),
    ("qc-pairs", "Read-Paare gelesen", "Read pairs read"),
    ("qc-info", "zur Information", "for information"),
    ("method-text", "Die Zahl der KIV-2-Kopien folgt aus der mittleren Tiefe von 1977 31-meren, die im KIV-2-Block von GRCh38 genau sechsmal vorkommen und in assemblierten Haplotypen in jeder KIV-2-Kopie stehen, im Verhältnis zur Tiefe der 31-mere aus dem Einzelkopie-Teil des LPA-Gens, die im ganzen Genom nur einmal vorkommen. Das 95-%-Intervall folgt aus der Schwankung der Tiefe zwischen 10-kb-Blöcken. Für die Aufteilung auf die beiden Chromosomen zählt das Programm 580 31-mere, die nur in einem Teil der KIV-2-Allele vorkommen; bilden ihre Anteile zwei Gipfel bei p und 1−p, ergibt p die Aufteilung. Für die Genotypen der drei Varianten zählt jedes Read über der Stelle als eine Stimme für die Referenz oder die Variante, je nachdem, welche Base die meisten seiner 31-mere dort tragen; daraus folgt der Genotyp mit einem Binomialmodell.", "The number of KIV-2 copies follows from the mean depth of 1977 31-mers that occur exactly six times in the KIV-2 block of GRCh38 and stand in every KIV-2 copy of assembled haplotypes, relative to the depth of 31-mers from the single-copy part of the LPA gene that occur only once in the whole genome. The 95 % interval follows from the depth variation between 10 kb blocks. For the split between the two chromosomes the program counts 580 31-mers that occur in only part of the KIV-2 alleles; when their fractions form two peaks at p and 1−p, p gives the split. For the genotypes of the three variants every read over the site counts as one vote for the reference or the variant, by the base most of its 31-mers there carry; a binomial model gives the genotype."),
    ("method-paper", "Forschungsbericht und Software: { $link }", "Research report and software: { $link }"),
    ("val-dev", "{ $samples } Genome mit assemblierten Haplotypen (HPRC, Entwicklung): mittlerer Fehler { $mae } KIV-2-Kopien (KILDA { $kilda_mae }), auf 1 Kopie genau { $within1 }, auf 2 Kopien { $within2 }, Intervall trifft { $ci_cover } von { $samples }; aufgeteilt { $split }, Fehler kleineres Allel { $split_mae }; Genotypen { $gt_right } von { $gt_known } richtig", "{ $samples } genomes with assembled haplotypes (HPRC, development): mean error { $mae } KIV-2 copies (KILDA { $kilda_mae }), within 1 copy { $within1 }, within 2 copies { $within2 }, interval covers { $ci_cover } of { $samples }; split { $split }, error of the smaller allele { $split_mae }; genotypes { $gt_right } of { $gt_known } right"),
    ("val-check", "{ $samples } weitere Genome (HPRC, Prüfsatz): mittlerer Fehler { $mae } KIV-2-Kopien (KILDA { $kilda_mae }), auf 1 Kopie genau { $within1 }, auf 2 Kopien { $within2 }, Intervall trifft { $ci_cover } von { $samples }; aufgeteilt { $split }, Fehler kleineres Allel { $split_mae }; Genotypen { $gt_right } von { $gt_known } richtig", "{ $samples } further genomes (HPRC, check set): mean error { $mae } KIV-2 copies (KILDA { $kilda_mae }), within 1 copy { $within1 }, within 2 copies { $within2 }, interval covers { $ci_cover } of { $samples }; split { $split }, error of the smaller allele { $split_mae }; genotypes { $gt_right } of { $gt_known } right"),
    ("limit-blood", "Der Lp(a)-Wert hängt außer von der KIV-2-Zahl von weiteren Varianten und anderen Faktoren ab; die Kopienzahl ersetzt keine Messung im Blut.", "Besides the KIV-2 number the Lp(a) level depends on further variants and other factors; the copy number does not replace a blood measurement."),
    ("limit-split", "Die Aufteilung auf die Chromosomen gelingt nur in etwa der Hälfte der Genome und ist auf etwa ±1 bis 2 Kopien genau; welche Allel-Größe welches Chromosom trägt, bleibt offen.", "The split between the chromosomes succeeds in about half of the genomes and is accurate to about ±1 to 2 copies; which chromosome carries which allele size stays open."),
    ("limit-depth", "Die Tiefe schwankt um 2 bis 4 % zwischen Abschnitten von LPA; das begrenzt die Genauigkeit auf etwa ±1 Kopie.", "Depth varies by 2 to 4 % between parts of LPA; this limits the accuracy to about ±1 copy."),
    ("limit-low-depth", "Die Tiefe dieser Probe liegt unter dem geprüften Bereich; die Kopienzahl ist unsicherer als angegeben.", "The depth of this sample lies below the validated range; the copy number is less certain than stated."),
    ("limit-uncertain", "Unsichere Genotypen in dieser Probe: { $ids }.", "Uncertain genotypes in this sample: { $ids }."),
];

fn tx(key: &str, args: Value) -> Value {
    if args.as_object().map_or(true, |m| m.is_empty()) { json!({"key": key}) } else { json!({"key": key, "args": args}) }
}

/// all messages of one language in Fluent syntax
pub fn ftl(de: bool) -> String {
    MSG.iter().map(|(k, d, e)| format!("{k} = {}\n", if de { d } else { e })).collect()
}

/// a message with its arguments, from the Fluent text of the part (one line per message)
pub fn resolve(ftl: &str, t: &Value) -> String {
    let key = t["key"].as_str().unwrap_or("");
    let Some(mut s) = ftl.lines().find_map(|l| l.strip_prefix(key).and_then(|r| r.strip_prefix(" = ")).map(|x| x.to_string())) else {
        return format!("[{key}]");
    };
    if let Some(args) = t["args"].as_object() {
        for (k, v) in args {
            let v = if v.is_object() { resolve(ftl, v) } else { v.as_str().map(|x| x.to_string()).unwrap_or_else(|| v.to_string()) };
            s = s.replace(&format!("{{ ${k} }}"), &v);
        }
    }
    s
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

/// one decimal, as printed in the TSV
fn d1(x: f64) -> String {
    format!("{x:.1}")
}

pub fn crc(bytes: &[u8]) -> String {
    let mut c = flate2::Crc::new();
    c.update(bytes);
    format!("{:08x}", c.sum())
}

/// the header of the run log next to the result, when there is one, and its last time stamp
pub fn log_info(prefix: &str) -> (Option<Value>, Option<f64>) {
    let Ok(t) = std::fs::read_to_string(format!("{prefix}.log.jsonl")) else { return (None, None) };
    let ev: Vec<Value> = t.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    let head = ev.iter().find(|e| e["kind"] == "header").cloned();
    let end = ev.iter().filter_map(|e| e["t"].as_f64()).fold(None, |a: Option<f64>, x| Some(a.map_or(x, |a| a.max(x))));
    (head, end)
}

/// read PREFIX.json and check that it is an lpa-wgs result
pub fn load(prefix: &str) -> Result<(Vec<u8>, Value), String> {
    let raw = std::fs::read(format!("{prefix}.json")).map_err(|e| format!("{prefix}.json: {e}"))?;
    let rep: Value = serde_json::from_slice(&raw).map_err(|e| format!("{prefix}.json: {e}"))?;
    if rep["schema"] != "genome.lpa.v1" {
        return Err(format!("{prefix}.json is not an lpa-wgs result"));
    }
    Ok((raw, rep))
}

fn call_key(c: &str) -> &'static str {
    match c {
        "0/0" => "call-0",
        "0/1" => "call-1",
        "1/1" => "call-2",
        _ => "call-u",
    }
}

fn effect_key(e: &str) -> &'static str {
    if e.contains("lowers") { "eff-null" } else { "eff-raise" }
}

/// the report part from the result `PREFIX.json` (read from `prefix`)
pub fn build(prefix: &str) -> Result<Value, String> {
    let (raw, rep) = load(prefix)?;
    let empty = vec![];
    let k = &rep["kiv2"];
    let al = &rep["kiv2_alleles"];
    let vars = rep["variants"].as_array().unwrap_or(&empty);
    let sample = std::path::Path::new(prefix).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let file = format!("{sample}.json");
    let (head_log, runtime) = log_info(prefix);
    let head = json!({
        "title": tx("title", json!({})),
        "tool": "lpa-wgs",
        "version": rep["version"],
        "commit": head_log.as_ref().map(|h| h["commit"].clone()).unwrap_or(json!(option_env!("LPA_WGS_COMMIT"))),
        "sample": sample,
        "inputs": head_log.as_ref().map(|h| h["inputs"].clone()).unwrap_or(json!([])),
        "data": [{"name": "GRCh38 LPA window chr6:160450000-160700000", "version": "built in"}],
        "runtime_s": runtime.map(|t| (t * 10.0).round() / 10.0),
        "result": {"file": file, "schema": rep["schema"], "crc32": crc(&raw)},
        "notice": tx("ruo", json!({})),
    });

    let depth = f(&k["norm_depth"]);
    let cv = f(&k["block_cv"]);
    let depth_ok = depth >= MIN_DEPTH;
    let lv = if depth_ok && cv <= 0.10 { "certain" } else { "partial" };
    let mut findings = vec![json!({"id": "kiv2", "text": tx("kiv2-total", json!({"copies": d1(f(&k["kiv2"])), "low": d1(f(&k["low"])), "high": d1(f(&k["high"]))})), "certainty": {"level": lv}, "source": {"file": file, "path": "kiv2"}})];
    if al.is_object() {
        let sm = f(&al["smaller"]);
        findings.push(json!({"id": "kiv2-alleles", "text": tx("kiv2-alleles", json!({"smaller": d1(sm), "larger": d1(f(&al["larger"])), "kiv": format!("{:.0}", sm + OTHER_KIV)})), "certainty": {"level": "partial"}, "source": {"file": file, "path": "kiv2_alleles"}}));
        if sm + OTHER_KIV <= SMALL_ISOFORM {
            findings.push(json!({"id": "kiv2-small", "text": tx("kiv2-small", json!({})), "certainty": {"level": "partial"}, "source": {"file": file, "path": "kiv2_alleles.smaller"}}));
        }
    } else if rep.get("kiv2_alleles").is_some() {
        findings.push(json!({"id": "kiv2-alleles", "text": tx("kiv2-nosplit", json!({})), "certainty": {"level": "none"}, "source": {"file": file, "path": "kiv2_alleles"}}));
    }
    let mut uncertain = vec![];
    for (i, v) in vars.iter().enumerate() {
        let c = s(&v["call"]);
        if call_key(&c) == "call-u" {
            uncertain.push(s(&v["id"]));
        }
        findings.push(json!({"id": s(&v["id"]), "text": tx("variant", json!({"id": s(&v["id"]), "effect": tx(effect_key(&s(&v["effect"])), json!({})), "call": tx(call_key(&c), json!({}))})),
            "certainty": {"level": if call_key(&c) == "call-u" { "none" } else { "certain" }}, "source": {"file": file, "path": format!("variants[{i}]")}}));
    }

    let col = |ks: &[&str]| ks.iter().map(|k| tx(k, json!({}))).collect::<Vec<_>>();
    let r2 = |x: f64| (x * 100.0).round() / 100.0;
    let mut krows = vec![
        json!([tx("row-total", json!({})), r2(f(&k["kiv2"]))]),
        json!([tx("row-low", json!({})), r2(f(&k["low"]))]),
        json!([tx("row-high", json!({})), r2(f(&k["high"]))]),
    ];
    if al.is_object() {
        krows.push(json!([tx("row-smaller", json!({})), r2(f(&al["smaller"]))]));
        krows.push(json!([tx("row-larger", json!({})), r2(f(&al["larger"]))]));
    }
    let vrows: Vec<Value> = vars.iter().map(|v| json!([v["id"], v["pos_grch38"], format!("{}>{}", s(&v["refb"]), s(&v["alt"])), v["call"], v["ref_depth"], v["alt_depth"], v["quality"]])).collect();
    let results = json!([
        {"id": "kiv2", "kind": "table", "title": tx("table-kiv2", json!({})), "columns": col(&["col-what", "col-value"]), "rows": krows},
        {"id": "variants", "kind": "table", "title": tx("table-variants", json!({})), "columns": col(&["col-variant", "col-pos", "col-change", "col-call", "col-ref", "col-alt", "col-gq"]), "rows": vrows},
        {"id": "kiv2_interval", "kind": "chart", "title": tx("chart-kiv2", json!({})), "chart": {"type": "interval", "x": {"label": tx("chart-copies", json!({})), "values": [r2(f(&k["low"])), r2(f(&k["kiv2"])), r2(f(&k["high"]))]},
            "y": {"label": tx("row-total", json!({})), "values": [0]}}},
    ]);

    let quality = vec![
        json!({"id": "norm_depth", "label": tx("qc-depth", json!({})), "value": r2(depth), "ok": depth_ok, "requirement": tx("qc-depth-req", json!({}))}),
        json!({"id": "block_cv", "label": tx("qc-cv", json!({})), "value": (cv * 1000.0).round() / 1000.0, "ok": cv <= 0.10, "requirement": tx("qc-cv-req", json!({}))}),
        json!({"id": "genotypes", "label": tx("qc-gt", json!({})), "value": uncertain.is_empty(), "ok": uncertain.is_empty(), "requirement": tx("qc-gt-req", json!({}))}),
        json!({"id": "read_pairs", "label": tx("qc-pairs", json!({})), "value": rep["read_pairs"], "ok": Value::Null, "requirement": tx("qc-info", json!({}))}),
    ];
    let all_ok = quality.iter().all(|q| q["ok"].as_bool() != Some(false));
    let validation: Vec<Value> = VALIDATION
        .iter()
        .map(|v| json!({"id": v.id, "text": tx(&format!("val-{}", v.id), json!({"samples": v.samples, "mae": v.mae, "kilda_mae": v.kilda_mae, "within1": v.within1, "within2": v.within2, "ci_cover": v.ci_cover, "split": v.split, "split_mae": v.split_mae, "gt_right": v.gt_right, "gt_known": v.gt_known})), "source": format!("validation/results/{}.txt", v.id)}))
        .collect();
    let mut limits: Vec<Value> = ["limit-blood", "limit-split", "limit-depth"].iter().map(|k| json!({"text": tx(k, json!({})), "sample": false})).collect();
    if !depth_ok {
        limits.push(json!({"text": tx("limit-low-depth", json!({})), "sample": true}));
    }
    if !uncertain.is_empty() {
        limits.push(json!({"text": tx("limit-uncertain", json!({"ids": uncertain.join(", ")})), "sample": true}));
    }
    let tool_ref = if DOI.is_empty() {
        json!({"id": "lpa-wgs", "apa": format!("Jungwirth, P. (2026). lpa-wgs: LPA KIV-2 copy number and Lp(a) variants from whole-genome sequencing (Version {}) [Computer software].", s(&rep["version"])), "url": REPO})
    } else {
        json!({"id": "lpa-wgs", "apa": format!("Jungwirth, P. (2026). lpa-wgs: LPA KIV-2 copy number and Lp(a) variants from whole-genome sequencing (Version {}) [Computer software]. Zenodo.", s(&rep["version"])), "doi": DOI})
    };
    let refs = vec![
        tool_ref,
        json!({"id": "kronenberg2022", "apa": "Kronenberg, F., Mora, S., Stroes, E. S. G., et al. (2022). Lipoprotein(a) in atherosclerotic cardiovascular disease and aortic stenosis: a European Atherosclerosis Society consensus statement. European Heart Journal, 43(39), 3925–3946.", "doi": "10.1093/eurheartj/ehac361"}),
        json!({"id": "clarke2009", "apa": "Clarke, R., Peden, J. F., Hopewell, J. C., et al. (2009). Genetic variants associated with Lp(a) lipoprotein level and coronary disease. New England Journal of Medicine, 361(26), 2518–2528.", "doi": "10.1056/NEJMoa0902604"}),
        json!({"id": "kyriakou2014", "apa": "Kyriakou, T., Seedorf, U., Goel, A., et al. (2014). A common LPA null allele associates with lower lipoprotein(a) levels and coronary artery disease risk. Arteriosclerosis, Thrombosis, and Vascular Biology, 34(9), 2095–2099.", "doi": "10.1161/ATVBAHA.114.303716"}),
        json!({"id": "kilda", "apa": "Molitor, C., Labidi, T., Rimbert, A., Cariou, B., Di Filippo, M., & Bardel, C. (2025). KILDA: identifying KIV-2 repeats from kmers. NAR Genomics and Bioinformatics, 7(2), lqaf070.", "doi": "10.1093/nargab/lqaf070"}),
        json!({"id": "hprc", "apa": "Liao, W.-W., Asri, M., Ebler, J., et al. (2023). A draft human pangenome reference. Nature, 617, 312–324.", "doi": "10.1038/s41586-023-05896-x"}),
        json!({"id": "hgsvc", "apa": "Logsdon, G. A., Ebert, P., Audano, P. A., et al. (2025). Complex genetic variation in nearly complete human genomes. Nature, 644, 430–441."}),
    ];
    let link = if DOI.is_empty() { REPO.to_string() } else { format!("https://doi.org/{DOI}") };
    let mut part = Map::new();
    part.insert("schema".into(), json!(SCHEMA));
    part.insert("head".into(), head);
    part.insert("findings".into(), json!(findings));
    part.insert("results".into(), results);
    part.insert("quality".into(), json!({"ok": all_ok, "items": quality}));
    part.insert("method".into(), json!({"text": tx("method-text", json!({})), "paper": {"text": tx("method-paper", json!({"link": link})), "doi": DOI, "url": REPO}}));
    part.insert("validation".into(), json!(validation));
    part.insert("limits".into(), json!(limits));
    part.insert("references".into(), json!(refs));
    part.insert("messages".into(), json!({"de": ftl(true), "en": ftl(false)}));
    let body = serde_json::to_string(&Value::Object(part.clone())).unwrap();
    part.insert("checksum".into(), json!({"algorithm": "crc32", "scope": "the part as compact JSON without this field", "value": crc(body.as_bytes())}));
    Ok(Value::Object(part))
}

/// write `PREFIX.report.json`
pub fn write(prefix: &str) -> Result<String, String> {
    let part = build(prefix)?;
    let out = format!("{prefix}.report.json");
    std::fs::write(&out, serde_json::to_string_pretty(&part).unwrap() + "\n").map_err(|e| format!("{out}: {e}"))?;
    Ok(out)
}

fn cell(v: &Value, r: &dyn Fn(&Value) -> String) -> String {
    if v.is_object() {
        r(v)
    } else if v.is_null() {
        "-".into()
    } else {
        v.as_str().map(|s| s.to_string()).unwrap_or_else(|| v.to_string())
    }
}

/// the part as plain text in one language (what a report shows, without layout)
pub fn text(part: &Value, de: bool) -> String {
    let m = s(&part["messages"][if de { "de" } else { "en" }]);
    let r = |t: &Value| resolve(&m, t);
    let h = &part["head"];
    let mut o = format!("{} · {} · lpa-wgs {} ({})\n{}\n", r(&h["title"]), s(&h["sample"]), s(&h["version"]), s(&h["commit"]), r(&h["notice"]));
    let empty = vec![];
    let list = |v: &Value| v.as_array().unwrap_or(&empty).clone();
    o.push_str(&format!("\n{}\n", r(&json!({"key": "sec-findings"}))));
    for f in list(&part["findings"]) {
        o.push_str(&format!("- {}\n", r(&f["text"])));
    }
    o.push_str(&format!("\n{}\n", r(&json!({"key": "sec-results"}))));
    for x in list(&part["results"]) {
        match x["kind"].as_str() {
            Some("table") => {
                o.push_str(&format!("{}\n  {}\n", r(&x["title"]), list(&x["columns"]).iter().map(|c| r(c)).collect::<Vec<_>>().join(" | ")));
                for row in list(&x["rows"]) {
                    o.push_str(&format!("  {}\n", list(&row).iter().map(|v| cell(v, &r)).collect::<Vec<_>>().join(" | ")));
                }
            }
            Some("chart") => o.push_str(&format!("{}: {}\n", r(&x["title"]), list(&x["chart"]["x"]["values"]).iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" / "))),
            _ => {}
        }
    }
    o.push_str(&format!("\n{}\n", r(&json!({"key": "sec-quality"}))));
    for q in list(&part["quality"]["items"]) {
        let mark = match q["ok"].as_bool() { Some(true) => "ok", Some(false) => "!!", None => "  " };
        o.push_str(&format!("{mark} {}: {} ({})\n", r(&q["label"]), cell(&q["value"], &r), r(&q["requirement"])));
    }
    o.push_str(&format!("\n{}\n{}\n{}\n", r(&json!({"key": "sec-method"})), r(&part["method"]["text"]), r(&part["method"]["paper"]["text"])));
    o.push_str(&format!("\n{}\n", r(&json!({"key": "sec-validation"}))));
    for v in list(&part["validation"]) {
        o.push_str(&format!("- {}\n", r(&v["text"])));
    }
    o.push_str(&format!("\n{}\n", r(&json!({"key": "sec-limits"}))));
    for l in list(&part["limits"]) {
        o.push_str(&format!("- {}\n", r(&l["text"])));
    }
    o.push_str(&format!("\n{}\n", r(&json!({"key": "sec-references"}))));
    for x in list(&part["references"]) {
        let link = x["doi"].as_str().map(|d| format!("https://doi.org/{d}")).unwrap_or_else(|| s(&x["url"]));
        o.push_str(&format!("- {} {link}\n", s(&x["apa"])));
    }
    o
}

/// `lpa-wgs report PREFIX.json [--text de|en]`
pub fn run(a: &[String]) {
    let Some(j) = a.first() else { crate::errors::fail("LW-E001", "usage: lpa-wgs report PREFIX.json [--text de|en]") };
    let prefix = j.strip_suffix(".json").unwrap_or(j);
    if !std::path::Path::new(&format!("{prefix}.json")).is_file() {
        crate::errors::fail("LW-E021", &format!("{prefix}.json not found"));
    }
    let out = write(prefix).unwrap_or_else(|e| if e.contains("not an lpa-wgs") || e.contains(".json:") { crate::errors::fail("LW-E021", &e) } else { crate::errors::fail("LW-E020", &e) });
    match a.iter().position(|x| x == "--text") {
        Some(i) => {
            let part: Value = serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
            print!("{}", text(&part, a.get(i + 1).map_or(false, |l| l == "de")));
        }
        None => eprintln!("[report] wrote {out}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(s: &str) -> Vec<String> {
        let mut v: Vec<String> = s.match_indices("{ $").map(|(i, _)| s[i + 3..].split(' ').next().unwrap().to_string()).collect();
        v.sort();
        v
    }

    /// both languages have every message with the same arguments
    #[test]
    fn messages_complete() {
        let mut seen = std::collections::HashSet::new();
        for (k, d, e) in MSG {
            assert!(seen.insert(*k), "{k} twice");
            assert_eq!(vars(d), vars(e), "{k}: arguments differ between German and English");
            assert!(!d.is_empty() && !e.is_empty());
        }
    }

    fn field<'a>(line: &'a str, name: &str) -> &'a str {
        line.split('\t').find_map(|x| x.strip_prefix(name)).unwrap_or_else(|| panic!("{name} missing in {line}")).trim()
    }

    /// the validation numbers are those of validation/results/<id>.txt
    #[test]
    fn validation_numbers() {
        let root = env!("CARGO_MANIFEST_DIR");
        for v in &VALIDATION {
            let t = std::fs::read_to_string(format!("{root}/validation/results/{}.txt", v.id)).unwrap();
            let line = |p: &str| t.lines().find(|l| l.starts_with(p)).unwrap_or_else(|| panic!("{p} missing in {}", v.id));
            let l = line("lpa-wgs KIV-2\t");
            let n = |x: &str| x.parse::<u64>().unwrap();
            assert_eq!(n(field(l, "n ")), v.samples, "{}", v.id);
            assert_eq!(field(l, "MAE "), v.mae, "{}", v.id);
            assert_eq!(n(field(l, "within 1 ")), v.within1, "{}", v.id);
            assert_eq!(n(field(l, "within 2 ")), v.within2, "{}", v.id);
            assert_eq!(field(l, "CI95 covers "), format!("{}/{}", v.ci_cover, v.samples), "{}", v.id);
            assert_eq!(field(line("KILDA KIV-2\t"), "MAE "), v.kilda_mae, "{}", v.id);
            let a = line("lpa-wgs allele split\t");
            assert_eq!(a.split('\t').nth(1).unwrap(), format!("{} of {} split", v.split, v.samples), "{}", v.id);
            assert_eq!(field(a, "smaller allele MAE "), v.split_mae, "{}", v.id);
            let (mut right, mut known) = (0, 0);
            for g in t.lines().filter(|l| l.starts_with("genotype\t")) {
                let f: Vec<&str> = g.split('\t').collect();
                if f[2] != "lpa-wgs" || f[3] == "truth unknown" {
                    continue;
                }
                known += n(f[4]);
                if f[3] == "right" {
                    right += n(f[4]);
                }
            }
            assert_eq!((right, known), (v.gt_right, v.gt_known), "{}", v.id);
        }
    }

    /// README states the validation numbers of validation/results
    #[test]
    fn readme_numbers() {
        // Windows checkouts may carry CRLF
        let r = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md")).unwrap().replace("\r\n", "\n");
        for v in &VALIDATION {
            for want in [
                format!("| mean absolute error | {} | {} |", v.mae, v.kilda_mae),
                format!("| within 1 copy | {} |", v.within1),
                format!("| within 2 copies | {} |", v.within2),
                format!("| 95 % interval covers the truth | {} |", v.ci_cover),
                format!("all {} ", v.gt_known),
                format!("{} of\n{} {}", v.split, v.samples, "").trim_end().to_string(),
            ] {
                let flat = r.replace('\n', " ");
                let w = want.replace('\n', " ");
                assert!(flat.contains(&w), "README lacks {w:?} ({})", v.id);
            }
        }
    }

    /// a part from a small result: every key resolves in both languages, the checksum holds
    #[test]
    fn part_from_result() {
        let dir = std::env::temp_dir().join(format!("lpa-wgs-report-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("S1");
        let p = p.to_str().unwrap();
        let rep = json!({"schema": "genome.lpa.v1", "tool": "lpa-wgs", "version": "9.9.9", "sample": "S1", "input": "x", "read_pairs": 1000,
            "kiv2": {"kiv2": 24.6, "low": 22.9, "high": 26.3, "norm_depth": 30.0, "kiv2_depth": 369.0, "block_cv": 0.03},
            "kiv2_alleles": {"smaller": 10.2, "larger": 14.4, "support": 60},
            "variants": [
                {"id": "rs10455872", "pos_grch38": 160589086, "refb": "A", "alt": "G", "ref_depth": 14.0, "alt_depth": 15.0, "call": "0/1", "alt_alleles": 1, "quality": 99.0, "effect": "raises Lp(a) (Clarke 2009)"},
                {"id": "rs41272114", "pos_grch38": 160585045, "refb": "C", "alt": "T", "ref_depth": 3.0, "alt_depth": 0.0, "call": "uncertain", "alt_alleles": 0, "quality": 9.0, "effect": "splice-site null allele, lowers Lp(a) (Kyriakou 2014)"}],
            "seconds": 1.0});
        std::fs::write(format!("{p}.json"), rep.to_string()).unwrap();
        let part = build(p).unwrap();
        let mut body = part.clone();
        let sum = body.as_object_mut().unwrap().remove("checksum").unwrap();
        assert_eq!(sum["value"], crc(serde_json::to_string(&body).unwrap().as_bytes()));
        for de in [true, false] {
            let t = text(&part, de);
            assert!(!t.contains("{ $") && !t.contains("[kiv") && !t.contains("[call") && !t.contains("[eff"), "unresolved text:\n{t}");
        }
        let en = text(&part, false);
        assert!(en.contains("KIV-2 copies of both chromosomes together: 24.6 (95 %: 22.9 to 26.3)"), "{en}");
        assert!(en.contains("about 10.2 and 14.4 KIV-2 copies; the smaller allele corresponds to an isoform of about 19 kringle IV"), "{en}");
        assert!(en.contains("range of small isoforms"), "{en}");
        assert!(en.contains("rs10455872 (raises Lp(a)): present once (0/1)"), "{en}");
        assert!(en.contains("rs41272114 (splice site, null allele, lowers Lp(a)): uncertain"), "{en}");
        assert!(en.contains("Uncertain genotypes in this sample: rs41272114."), "{en}");
        assert_eq!(part["quality"]["ok"], false);
        let de = text(&part, true);
        assert!(de.contains("rs10455872 (erhöht Lp(a)): einmal vorhanden (0/1)"), "{de}");
        std::fs::remove_dir_all(&dir).ok();
    }
}
