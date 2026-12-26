# lpa-wgs

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.24794404.svg)](https://doi.org/10.5281/zenodo.24794404)

LPA from whole-genome sequencing reads: the number of KIV-2 repeats of both chromosomes together
with a 95 % interval, the copies of each allele where the reads tell them apart, and the genotypes
of the Lp(a) variants rs10455872, rs3798220 and rs41272114. A single Rust program, no external tool
at run time, no reference data to download (the LPA panel is built into the program). It replaces
KILDA. Research use only; it does not measure the Lp(a) level in
the blood.

Current release: 0.1.0 (3 December 2026). Software report:
[PDF](docs/paper/lpa-wgs-report.pdf), [HTML](docs/paper/lpa-wgs-report.html). Research page with
the report as full text (German and English):
[pjlabs.dev/forschung/lpa-wgs](https://pjlabs.dev/forschung/lpa-wgs). What changed since the
release (result page with the tabs "Result" and "Details", `PREFIX.details.json`, box plots) is in
the section "Unreleased" of [CHANGELOG.md](CHANGELOG.md); the numbers below are the same for both.

- **Input:** paired FASTQ, one FASTQ (single-end, interleaved or standard input), or an indexed
  BAM/CRAM on GRCh38 or GRCh37 (only the LPA window of chromosome 6 and the unmapped reads are
  read). All give the same result.
- **KIV-2 copies:** mean depth of the 1977 core 31-mers of the KIV-2 block (six times in GRCh38,
  nowhere else, and in every KIV-2 copy of at least 80 % of 156 assembled haplotypes), relative to
  the single-copy part of LPA, with an interval from the depth spread between 10 kb blocks.
- **Alleles:** 580 31-mers that only part of the KIV-2 alleles carry; two peaks at p and 1−p give
  the split.
- **Variants:** binomial genotypes from the 31-mers around each site.
- **Output:** `PREFIX.tsv`, `PREFIX.json` (`genome.lpa.v1`), the measurements behind it
  `PREFIX.details.json` (`genome.lpa.details.v1`), a result page `PREFIX.html` in German and English
  with the tabs "Result" and "Details" and figures of every core result (the switches work without
  JavaScript), the report part `PREFIX.report.json` for Genome, and a run log with every decision
  and stable error codes. MCP server: `lpa-wgs mcp`.

## Quickstart

```bash
# macOS (Linux: lpa-wgs-linux-x86_64.tar.gz; Windows: the .zip and lpa-wgs-start.bat, see Start)
curl -fsSL https://github.com/pjlabsdev/lpa-wgs/releases/latest/download/lpa-wgs-macos.tar.gz | tar xz
bash lpa-wgs/lpa-wgs-start.command
# drag a BAM, CRAM or FASTQ (R1) into the window and press Enter; the result page opens
```

Nothing to set up first: the LPA panel is built into the program. From the command line:

```bash
lpa-wgs/lpa-wgs sample.bam out/sample      # 30x whole-genome BAM: under a second
open out/sample.html                       # Linux: xdg-open
```

## Why this is different

- **KIV-2 copy number you can trust, with an interval.** On 57 HGSVC3 genomes it had never seen
  (assembly truth, measured once with the frozen version) the mean error is 0.75 copies against
  3.75 for KILDA; 42 genomes within 1 copy against 0, and the 95 % interval covers the truth in 56.
  KILDA gives no interval.
- **No wrong genotype** of the Lp(a) variants rs10455872, rs3798220 and rs41272114 in any set:
  170 right on the unseen genomes; with too few reads it says uncertain instead of guessing.
- **Much faster:** 0.43 s and 58 MB from a 30x BAM against 5683 s and 7.3 GB for
  KILDA (HG002, Apple M5); 263 s from the FASTQ pair against 2873 s.
- **One program, nothing to download besides it:** Rust, no jellyfish, no reference data;
  macOS, Linux and Windows; FASTQ, BAM and CRAM; MCP server for agents (`lpa-wgs mcp`).

All numbers come from `validation/results` and are explained in the tables below.

## Validation

Truth: haplotype-resolved assemblies of the Human Pangenome Reference Consortium (HPRC); KIV-2
copies of each haplotype counted in the assembly. Reads: 30x Illumina genomes of the same samples
from the 1000 Genomes Project. Numbers from `lpa-wgs-validate` ([validation](validation/README.md),
`validation/results/dev.txt` and `check.txt`). The development set set the parameters; the check
set decided every change as well, so neither is unseen. KILDA (commit 7407593, jellyfish 2.3.1) ran on
the same reads.

| 145 check samples (KIV-2 copies, both chromosomes) | lpa-wgs | KILDA |
|---|---|---|
| mean absolute error | 0.57 | 3.44 |
| median error | −0.09 | −3.25 |
| within 1 copy | 124 | 5 |
| within 2 copies | 142 | 19 |
| 95 % interval covers the truth | 144 | (none given) |

| 78 development samples | lpa-wgs | KILDA |
|---|---|---|
| mean absolute error | 0.64 | 3.59 |
| within 1 copy | 62 | 0 |
| within 2 copies | 76 | 10 |
| 95 % interval covers the truth | 77 | (none given) |

Genotypes: lpa-wgs called all 434 known genotypes of the check set and all 234 of the development
set right; KILDA reported one wrong carrier status (rs41272114). The allele split succeeded in 63 of
145 check samples with a mean error of 0.88 copies for the smaller allele (40 of 78, 0.94 in
development).

In the development set the interval misses one sample, HG01891: the estimate is 59.0 copies, its
assembly has 53. Its 31-mers that stand in only 5 to 47 copies of the assembly have the depth
per copy of the other samples (1.04 to 1.07 times the single-copy depth), those in all 53 copies
have 1.15, which points to KIV-2 copies that the assembly lacks
([validation](validation/README.md#one-sample-against-its-assembly)).

Fewer reads (`validation/results/depth`, the same pairs dropped for both tools):

| depth (145 check samples) | lpa-wgs MAE | KILDA MAE | lpa-wgs within 1 | KILDA within 1 | interval covers |
|---|---|---|---|---|---|
| 30x | 0.57 | 3.44 | 124 | 5 | 144/145 |
| 15x | 0.78 | 3.42 | 101 | 8 | 145/145 |
| 10x | 0.87 | 3.50 | 97 | 9 | 145/145 |
| 5x | 1.08 | 3.57 | 79 | 12 | 145/145 |

At 5x lpa-wgs reports 250 of 434 genotypes as uncertain (quality below 20) rather than guessing
(10x: 35); none of its genotypes was wrong at any depth.

Unseen set (`validation/results/unseen.txt`): 57 genomes of the Human Genome Structural Variation
Consortium (HGSVC3) that are in no other set, measured once with the frozen version (tag
`unseen-frozen-1`) and not looked at before.

| 57 unseen samples | lpa-wgs | KILDA |
|---|---|---|
| mean absolute error | 0.75 | 3.75 |
| median error | −0.21 | −3.83 |
| within 1 copy | 42 | 0 |
| within 2 copies | 55 | 6 |
| 95 % interval covers the truth | 56 | (none given) |

The core 31-mers came after this measurement and were decided on the development and check
samples. With them the same 57 samples, which are no longer unseen, give a mean error of 0.67 copies,
48 within one copy, and the interval covers 56 (`validation/results/unseen_again.txt`).

Genotypes on the unseen set: 170 right, none wrong (one with unknown truth). Other inputs: three
GRCh37 alignments (`grch37.txt`, mean error 0.57) and two whole 30x genomes (`wholegenome.txt`,
0.14; KILDA 1.95).

## Run time

MacBook Air (Apple M5, 16 GB), HG002 at 30x (truth 38 copies), `validation/results/timing`,
measured with version 0.1.0, before the core 31-mers:

| | lpa-wgs | KILDA |
|---|---|---|
| BAM, 4 threads | 0.43 s, 58 MB | 5683 s, 7.3 GB |
| FASTQ pair, 4 threads | 263 s, 57 MB | 2873 s, 824 MB |
| KIV-2 copies | 38.2 (BAM), 37.9 (FASTQ) | 33.9 |

## Start

Download the package of your system from the
[releases page](https://github.com/pjlabsdev/lpa-wgs/releases/latest) (`lpa-wgs-macos.zip`,
`lpa-wgs-linux-x86_64.zip`, `lpa-wgs-windows-x86_64.zip`) and start `lpa-wgs-start.command`
(macOS, Linux) or `lpa-wgs-start.bat` (Windows). By hand:

    lpa-wgs SAMPLE.cram out/SAMPLE 8   # GRCh38/GRCh37 built in; other reference: add REF.fa
    lpa-wgs R1.fq.gz R2.fq.gz out/SAMPLE

## Documentation

- [How it works, step by step](docs/ablauf.html) (German: [docs/ablauf.de.html](docs/ablauf.de.html); open the file in a browser)
- [Manual](docs/manual/README.md): commands, method, files, switches, run log, error codes, MCP server
- [Validation](validation/README.md) and [changes](CHANGELOG.md)

## Contributing

Bug reports, validation results and code are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md).
Most wanted: samples with measured apo(a) isoform size or Lp(a) level next to the genome, and validation on other sequencing platforms.

## Citation

Jungwirth P. lpa-wgs: KIV-2 copy number and Lp(a) variants of LPA from whole-genome sequencing.
PJ Labs software report. 2026. https://doi.org/10.5281/zenodo.24794404 (all versions). Report:
[docs/paper/lpa-wgs-report.pdf](docs/paper/lpa-wgs-report.pdf).

Author: Peter Jungwirth, PJ Labs, ORCID [0009-0001-3351-1179](https://orcid.org/0009-0001-3351-1179)

## License

MIT, Peter Jungwirth, PJ Labs.
