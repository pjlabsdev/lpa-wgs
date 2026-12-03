//! A CRAM whose index has no container of unplaced reads (all reads on chr6) was read past its end
//! and stopped with LW-E014. It must give the same result as the BAM of the same reads.
//! tests/data/no_unplaced.*: 10,000 simulated read pairs from the built-in GRCh38 LPA window,
//! reference embedded in the CRAM (made with samtools view -C --output-fmt-option embed_ref=1).
use std::process::Command;

fn run(input: &str, out: &std::path::Path) -> String {
    let o = Command::new(env!("CARGO_BIN_EXE_lpa-wgs")).arg(input).arg(out).output().unwrap();
    assert!(o.status.success(), "{input}: {}", String::from_utf8_lossy(&o.stderr));
    let t = std::fs::read_to_string(out.with_extension("tsv")).unwrap();
    t.lines().nth(1).unwrap().split_once('\t').unwrap().1.to_string()
}

#[test]
fn cram_without_unplaced_reads_equals_bam() {
    let dir = std::env::temp_dir().join(format!("lpawgs_cram_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let d = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/");
    let c = run(&format!("{d}no_unplaced.cram"), &dir.join("c"));
    let b = run(&format!("{d}no_unplaced.bam"), &dir.join("b"));
    assert_eq!(c, b);
    let _ = std::fs::remove_dir_all(&dir);
}
