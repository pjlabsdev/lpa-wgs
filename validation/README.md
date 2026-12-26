# Validation

Every number in README, paper and pull requests comes from `lpa-wgs-validate` and the files in
`validation/results`.

## Truth

Haplotype-resolved assemblies, independent of KILDA:

- Human Pangenome Reference Consortium, release 2 (HPRC): development and check samples.
  Assembly-to-GRCh38 alignments (winnowmap) and assembly FASTA: `sources/hprc_*.tsv`.
- Human Genome Structural Variation Consortium, phase 3 (HGSVC3, Verkko assemblies): unseen
  samples. Contig-to-GRCh38 alignments and FASTA: `sources/hgsvc3_bam_fasta.tsv`.

For each haplotype `scripts/fetch_region.py` cuts the contig that spans both anchors
chr6:160 525 000 and 160 685 000 (the whole LPA gene with its KIV-2 block) and writes it plus
strand. `lpa-wgs-validate truth` then counts, in that sequence, the 31-mers that occur exactly six
times with KIV-2 spacing in GRCh38 (2741). The most frequent count is the number of KIV-2 copies
of the haplotype; `agree` says how many of the 2741 have that count. The allele of each variant is
the base between two exact 20-mer GRCh38 flanks. A haplotype with a deletion at the variant
counts as unknown (two in HPRC, rs10455872).

The truth of 574 haplotypes is in `truth/hprc.tsv` (460) and `truth/hgsvc3_unseen.tsv` (114).

## Samples

223 HPRC samples have both an assembly and a 30x Illumina genome of the 1000 Genomes Project
(`samples/hprc.txt`), split as for kir-wgs: development (`dev.txt`, 78) and check (`check.txt`,
145). Changes are decided on development and check.

The unseen set (`unseen.txt`, 57) are HGSVC3 samples that are not among the HPRC samples and
have a 30x genome of the 1000 Genomes Project. It is measured once with a frozen version.

## Reads

`scripts/extract_reads.sh` takes, from the 1000 Genomes 30x GRCh38 CRAM
(`sources/1000g_30x_cram.tsv`), the reads of chr6:160 450 000-160 700 000 and all unmapped reads.
lpa-wgs and KILDA run on these same reads. Whole-genome tests use
all reads of the CRAM.

## Baselines

`scripts/baselines.sh`: KILDA at commit 74075935a895787e2d58b0663f7f2dcf771da21c (jellyfish 2.3.1
and kilda.py with the commands of its kilda.nf and its GRCh38 k-mer files, without Nextflow).
KILDA calls a carrier when one alternative 31-mer is seen.

## Commands

| Command | What it does |
|---|---|
| `fetch_region.py S H BAM FASTA` | LPA region of one assembly haplotype to `truth/seq/S.hH.fa` |
| `lpa-wgs-validate truth truth/seq/*.fa` | truth lines: sample, haplotype, ok, contig, length, N, median, KIV-2 copies, agree, variant alleles |
| `lpa-wgs-validate core 0.8 truth/seq/DEV.h1.fa truth/seq/DEV.h2.fa ...` | the core KIV-2 31-mers (`data/kiv2_core_31mers.txt`): those whose count is the most frequent count of the KIV-2 31-mers in at least 80 % of the given haplotypes; given were the 156 haplotypes of the development samples |
| `extract_reads.sh S` | reads of one sample |
| `lpa-wgs sr/S.R1.fq.gz sr/S.R2.fq.gz OUT/S` | lpa-wgs on them |
| `baselines.sh S` | KILDA on the same reads |
| `lpa-wgs-validate --truth truth/hprc.tsv --samples samples/check.txt --lpa results/check --kilda results/kilda --name check` | the tables in `results/check.txt` |

## Results

- `results/dev.txt`, `results/check.txt`: copy number (mean absolute error, median error, within
  1 and 2 copies, coverage of the 95 % interval), allele split, genotypes, for lpa-wgs and KILDA.
- `results/dev/`, `results/check/`: lpa-wgs output per sample; `results/kilda/`: KILDA output
  per sample.

## Unseen

Measured once with the version tagged `unseen-frozen-1` (commit 51ff2ca); nothing was changed
after it (`results/unseen/`, `results/unseen.txt`, `results/unseen_points.tsv`):
`lpa-wgs-validate --truth truth/hgsvc3_unseen.tsv --samples samples/unseen.txt --lpa results/unseen
--kilda results/kilda --name unseen --points results/unseen_points.tsv`.
57 HGSVC3 samples: lpa-wgs mean absolute error 0.75 copies (KILDA 3.75), 42 within
one copy, interval covers 56 of 57, genotypes 170 right, none wrong. These samples are now used.

The same 57 samples again with the core KIV-2 31-mers (`results/unseen_again/`,
`results/unseen_again.txt`, `results/unseen_again_points.tsv`; `--name "unseen again"`): mean
absolute error 0.67 copies, 48 within one copy, interval covers 56 of 57, allele split 32 of 57 with
a mean error of the smaller allele of 0.75 copies (1.12 before), genotypes unchanged. The core
31-mers were chosen on the development samples alone, but after the first measurement, so this is
not a measurement on unseen data.

## Core KIV-2 31-mers

Of the 2737 KIV-2 31-mers, 760 are missing in some KIV-2 copies of many assembled haplotypes
(KIV-2 subtypes): their count in a haplotype is below its number of copies. The mean over all
2737 therefore counted samples with such copies too low and the others too high. The 1977 core
31-mers have the most frequent count in at least 80 % of the 156 development haplotypes. Their
depth per assembled copy is 1.033 times the single-copy depth (median of the 78 development
samples), because a sample lacks some single-copy 31-mers through its own variants (2.5 % per
haplotype on average in the assemblies; with only the 31-mers that both haplotypes carry the
median ratio is 1.005). The estimate divides by this factor.

| Set | Mean absolute error, all KIV-2 31-mers | core 31-mers | within 1 copy | interval covers |
|---|---|---|---|---|
| development, 78 | 0.76 | 0.64 | 58 → 62 | 78 → 77 |
| check, 145 | 0.75 | 0.57 | 104 → 124 | 143 → 144 |
| 57 HGSVC3 samples | 0.75 | 0.67 | 42 → 48 | 56 → 56 |
| check, 15x | 0.87 | 0.78 | 87 → 101 | 144 → 145 |
| check, 10x | 0.95 | 0.87 | 90 → 97 | 145 → 145 |
| check, 5x | 1.15 | 1.08 | 76 → 79 | 145 → 145 |

`LPA_KIV2_CORE=0` gives the column "all KIV-2 31-mers"; the result lines of all 223 samples are
then byte-identical to those of the version before.

Measured and not taken over, because the error did not fall: matching the GC content of the
single-copy 31-mers to that of the KIV-2 31-mers, normalising over the whole 250 kb window instead
of LPA, medians and trimmed means instead of means, and all reads of the genome instead of the
window.

### One sample against its assembly

HG01891 (development) is estimated at 59.0 copies, its assembly has 22 + 31 = 53, and the interval
(54.9 to 63.1) misses; with all KIV-2 31-mers it was 56.8. The 31-mers that stand in all 53
assembled copies have a depth per copy of 1.145 times the single-copy depth, those in 5 to 47
copies 1.04 to 1.07, where other samples are uniform. That is what copies missing in the assembly
would look like; it is not proven, and the truth is left as it is. It is the largest error of the
development samples (6.0 copies).

## Depth

`scripts/depth.sh` keeps a fixed pseudo-random half, third and sixth of the read pairs (about 15x,
10x and 5x; the same pairs in R1 and R2) and runs lpa-wgs and KILDA on them. Results:
`results/depth/{15x,10x,5x}_{dev,check}.txt`; one line per check sample (truth, lpa-wgs with
interval, KILDA, written with `--points`) in `results/depth/{15x,10x,5x}_check_points.tsv`. At 5x the single-copy 31-mer depth of the 223
samples is 3.96 to about 5; the report part counts a run below 4 as outside the validated range.

## GRCh37

`scripts/grch37.sh` cuts the LPA window (6:160 871 032-161 121 032) from three 1000 Genomes
phase 3 low-coverage BAMs on GRCh37 (4-7x, 100-bp reads, mapped reads only) and runs lpa-wgs.
lpa-wgs recognises GRCh37 by the length of chromosome 6 and logs it as a decision. Result
`results/grch37.txt`: KIV-2 error 0.57 copies on average (28.6/28, 20.3/20, 25.8/25), interval
covers 3 of 3, genotypes 8 right, 1 uncertain, none wrong.

## Whole genomes

All reads of the 1000 Genomes 30x CRAM, streamed with `samtools fastq` into `lpa-wgs -` and into
KILDA's jellyfish count (`results/wholegenome/`, `results/wholegenome.txt`): HG00099 with the
current version (stream 1048 s in the cloud), HG00126 with version 0.1 before the genotype vote per
read (its CRAM is no longer kept). The genome filter is what keeps reads from elsewhere in the
genome out of the count.
