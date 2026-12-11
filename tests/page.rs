//! The result page has the tabs "Result / Details" and the language switch, both working without
//! JavaScript (radio fields and CSS, e.g. in the macOS preview), and a figure for every core result.
//! The measurements behind it are in PREFIX.details.json; PREFIX.json keeps schema genome.lpa.v1.
use std::process::Command;

#[test]
fn page_with_details_tab_figures_and_switches_without_script() {
    let dir = std::env::temp_dir().join(format!("lpawgs_page_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let d = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/");
    let out = dir.join("p");
    let o = Command::new(env!("CARGO_BIN_EXE_lpa-wgs")).arg(format!("{d}no_unplaced.bam")).arg(&out).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let p = out.to_str().unwrap();

    let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("{p}.json")).unwrap()).unwrap();
    assert_eq!(j["schema"], "genome.lpa.v1");
    let det: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("{p}.details.json")).unwrap()).unwrap();
    assert_eq!(det["schema"], "genome.lpa.details.v1");
    // every KIV-2 31-mer of the panel is in the profile along the repeat, none before its origin
    let in_profile: u64 = det["kiv2_profile"]["bins"].as_array().unwrap().iter().map(|b| b["kmers"].as_u64().unwrap()).sum();
    assert_eq!(in_profile, det["reads"]["kiv2_31mers"].as_u64().unwrap());
    assert_eq!(det["map"]["kiv2_copies_grch38"].as_array().unwrap().len(), 6, "six KIV-2 copies of GRCh38");
    assert!(det["blocks"].as_array().unwrap().len() >= 10);
    assert_eq!(det["alleles"]["histogram"].as_array().unwrap().len(), 50);
    assert_eq!(det["variants"].as_array().unwrap().len(), 3);

    let h = std::fs::read_to_string(format!("{p}.html")).unwrap();
    // switches: radio fields with labels, shown and hidden by CSS alone
    for id in ["L-de", "L-en", "T-r", "T-d"] {
        assert_eq!(h.matches(&format!("id=\"{id}\"")).count(), 1, "{id}");
        assert!(h.contains(&format!("for=\"{id}\"")), "label for {id}");
    }
    for css in ["body:has(#L-de:checked) main.l-en", "body:has(#L-en:checked) main.l-de", "body:has(#T-r:checked) section.tab-d", "body:has(#T-d:checked) section.tab-r"] {
        assert!(h.contains(css), "{css}");
    }
    assert!(!h.contains("<button"), "no switch that needs a script");
    assert_eq!(h.matches("<section class=\"tab-d\">").count(), 2, "details tab in both languages");
    // figures per language: copies, gene map with depth, reads per variant, profile, markers (+ markers on the result tab when split)
    let per_lang = h.matches("<svg").count() / 2;
    assert!(per_lang >= 5, "{per_lang} figures per language");
    for want in ["Genkarte von LPA", "Gene map of LPA", "Reads je Variante", "Reads per variant", "KIV-2-Kopien entlang der Wiederholung", "Verteilung der Allel-Marker", "Tiefe je 10-kb-Block", "Entscheidungen des Programms", "Decisions of the program", "Parameter des Laufs"] {
        assert!(h.contains(want), "{want} missing");
    }
    // head: one input cell with file, assembly and reference, no own reference cell
    assert!(h.contains("no_unplaced.bam <span class=\"nw\">·&nbsp;GRCh38</span> <span class=\"nw\">·&nbsp;Referenz: eingebaut</span>"), "input line (de)");
    assert!(h.contains("no_unplaced.bam <span class=\"nw\">·&nbsp;GRCh38</span> <span class=\"nw\">·&nbsp;reference: built&nbsp;in</span>"), "input line (en)");
    assert!(!h.contains("GRCh38 LPA"), "the reference is not named twice");
    assert_eq!(h.matches("built into the program (chr6:160,450,000-160,700,000)").count(), 1, "reference explained in the input tooltip");
    let _ = std::fs::remove_dir_all(&dir);
}
