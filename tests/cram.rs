//! A CRAM decodes without reference FASTA through the reference built into the program
//! (refpack.rs) and gives the same reads as with the FASTA. The test file holds 285 records of the
//! 1000 Genomes 30x CRAM of HG00438 (GRCh38 chr6:160,531,000-160,532,000, re-compressed with
//! samtools 1.21); the expected MD5 is that of `lpa-wgs extract` with the GRCh38 FASTA
//! (Homo_sapiens_assembly38.fasta), which is too large for the repository.
use md5::{Digest, Md5};

#[test]
fn cram_without_fasta_gives_the_reads_of_the_fasta() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_lpa-wgs"))
        .args(["extract", &format!("{dir}/tests/data/lpa_hg00438.cram")])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let md5: String = Md5::digest(&out.stdout).iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(md5, "4cb9c095b721a4b547e05c14ad25e799");
    assert!(String::from_utf8_lossy(&out.stderr).contains("285 records, 104 pairs, 77 unpaired"));
}
