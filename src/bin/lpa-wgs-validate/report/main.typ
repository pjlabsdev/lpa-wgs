// lpa-wgs software report. Marked values come from validation/results (lpa-wgs-validate paper).
#set document(title: "«title»", author: "Peter Jungwirth")
#set page(
  paper: "a4",
  margin: (top: 18mm, bottom: 20mm, left: 15mm, right: 15mm),
  columns: 2,
  footer: context align(center, text(size: 7.5pt, fill: rgb("#56544C"))[#counter(page).display() / #counter(page).final().first()]),
)
#set columns(gutter: 6mm)
#set text(font: "IBM Plex Mono", size: 7.8pt, lang: "en", fill: rgb("#141413"))
#set par(justify: true, leading: 0.62em, spacing: 0.95em)
#set heading(numbering: none)
#show heading.where(level: 1): it => block(above: 1.4em, below: 0.7em, text(size: 11pt, weight: 500, it.body))
#show heading.where(level: 2): it => block(above: 1.1em, below: 0.55em, text(size: 9.2pt, weight: 500, fill: rgb("#a88600"), it.body))
#show strong: set text(weight: 500)
#show figure.caption: it => align(left, text(size: 7.6pt, it))
#set figure(gap: 0.7em)
#set table(stroke: (x, y) => if y == 0 { (bottom: 0.6pt + rgb("#141413")) } else { (bottom: 0.3pt + rgb("#D8D5CC")) }, inset: (x: 4pt, y: 3pt))
#show table: set text(size: 7.4pt)

#place(top + left, scope: "parent", float: true, clearance: 1.2em)[
#grid(columns: (1fr, auto), align: (left + horizon, right + horizon),
  text(size: 11pt, weight: 500)[PJ Labs],
  text(size: 7.6pt, fill: rgb("#56544C"))[Software report · preprint \ Version «version» · «date»])
#line(length: 100%, stroke: 1.2pt + rgb("#a88600"))

#v(0.6em)
#text(size: 15pt, weight: 500)[«title»]
#v(0.3em)
*Peter Jungwirth, MSc* · PJ Labs, Austria · ORCID 0009-0001-3351-1179 \
#text(size: 7.6pt, fill: rgb("#56544C"))[Software: https://github.com/pjlabsdev/lpa-wgs · DOI: «doi» · Licence: MIT]

#v(0.6em)
#block(fill: rgb("#F6F6F4"), inset: 9pt, radius: 2pt, width: 100%)[
*Summary.* The plasma level of lipoprotein(a) is largely set by the gene _LPA_: by the number of kringle IV type 2 (KIV-2) repeats, which sets the size of apolipoprotein(a), and by a few variants. The KIV-2 repeats are 5.5 kb long and nearly identical, so short reads cannot be placed among them. _lpa-wgs_ is a single Rust program that reads paired FASTQ, BAM or CRAM and estimates the KIV-2 copy number from the depth of 1977 31-mers that occur in every KIV-2 copy, against the depth of single-copy 31-mers of _LPA_; it adds a 95 % interval, a split between the two alleles where the reads allow it, and the genotypes of rs10455872, rs3798220 and rs41272114. It was measured against haplotype-resolved assemblies of the Human Pangenome Reference Consortium. On «chk_n» check samples the mean absolute error was «chk_mae» copies, against «chk_k_mae» for KILDA; the interval covered the truth in «chk_ci» of «chk_n», and none of «chk_gt_n» genotypes was wrong.«unseen_sum»

*Availability.* Source code, the validation program and all result tables are available under the MIT licence at https://github.com/pjlabsdev/lpa-wgs.
]

#block(stroke: (left: 2pt + rgb("#a88600")), inset: (left: 8pt, y: 4pt))[
*Highlights*
- One program without external tools at run time: FASTQ, BAM or CRAM on GRCh38 or GRCh37 in; KIV-2 copies with an interval and three Lp(a) variants out.
- KIV-2 copy number within one copy for «chk_w1» of «chk_n» check genomes; mean error «chk_mae» copies against «chk_k_mae» for KILDA.«unseen_hl»
- Accuracy holds at lower depth: «x5_mae» copies at 5×.
- No wrong genotype at any depth; uncertain genotypes are marked, not guessed.
- Research use only.
]

#block(fill: rgb("#FBF4D9"), inset: 7pt, radius: 2pt, width: 100%)[*Research use only.* lpa-wgs is not a medical device and has not been clinically validated. It does not measure the Lp(a) level, which needs a blood test.]
]

#figure(placement: top, scope: "parent", image("fig1.svg", width: 100%), caption: [*How lpa-wgs works.* At every start, the panel of 31-mers is derived from the built-in GRCh38 window of _LPA_. For every sample, the reads are scanned once; KIV-2 copies, the allele split and the genotypes are computed from the counts. Every step and every decision is written to the run log. The same picture as an interactive page: `docs/ablauf.html`.]) <fig1>

= Introduction
Lipoprotein(a) is a causal risk factor for atherosclerotic cardiovascular disease and aortic stenosis, and its plasma level is mostly genetic [@kronenberg]. The size of apolipoprotein(a) is set by the number of kringle IV type 2 (KIV-2) repeats in _LPA_; small isoforms go with high levels [@kronenberg]. Two variants, rs10455872 and rs3798220, raise the level [@clarke], and the splice-site variant rs41272114 is a null allele that lowers it [@kyriakou].

The KIV-2 repeats are 5.5 kb each and nearly identical, so short reads give no position within the block, but their number shows in the depth. KILDA estimates the KIV-2 copy number from 31-mers of whole-genome reads [@kilda]. The haplotype-resolved assemblies of the Human Pangenome Reference Consortium (HPRC) [@hprc] contain the whole KIV-2 block of both haplotypes for samples that also have 30× short reads of the 1000 Genomes Project [@kgp]. This gives a truth that is independent of any program: the number of KIV-2 copies of each haplotype and the alleles of the three variants.

_lpa-wgs_ follows the design of hla-wgs [@hlawgs] and kir-wgs [@kirwgs]: one Rust program, a truth from assemblies, a check set that decides every change, and an unseen set measured once.

= Results
== Design
lpa-wgs is one Rust program without run-time dependencies (@fig1). It reads paired FASTQ files, one FASTQ or a coordinate-sorted BAM or CRAM on GRCh38 or GRCh37; from alignments it takes the _LPA_ window and the unmapped reads. It reports the KIV-2 copy number of both chromosomes together with a 95 % interval, where the reads allow it the copies of each allele, and the genotypes of the three variants with a quality. It writes TSV, JSON, a report part for a combined genome report, a result page in German and English, and a run log of every step and decision.

== Copy number
The estimate was compared with the sum of KIV-2 copies of both assembled haplotypes (@fig2, @fig3, @tab1). On «dev_n» development samples the mean absolute error was «dev_mae» copies (KILDA «dev_k_mae»). On «chk_n» check samples it was «chk_mae» copies with a median error of «chk_med»; «chk_w1» were within one copy and «chk_w2» within two, and the largest error was «chk_max». KILDA had a mean absolute error of «chk_k_mae» with a median of «chk_k_med»: it undercounts, and «chk_k_w1» of «chk_n» were within one copy. The 95 % interval of lpa-wgs covered the truth in «chk_ci» of «chk_n» check samples.

«unseen_par»

#figure(placement: top, scope: "parent", image("fig2.svg", width: 100%), caption: [*Estimate against truth.* KIV-2 copies of both haplotypes in the assemblies (x) and the estimate from 30× short reads (y), for lpa-wgs and KILDA on the same reads. Dashed: estimate equals truth.]) <fig2>

#figure(placement: top, scope: "parent", image("fig3.svg", width: 100%), caption: [*Error per sample.* Estimate minus the KIV-2 copies of both assembled haplotypes for every sample of the development, check and unseen sets, lpa-wgs and KILDA on the same reads. Unseen: measured once with version 0.1.0; below it the same samples with the core 31-mers. Box: 25 % to 75 % of the samples, line: median, whiskers: to the furthest sample within 1.5 times the interquartile range, dots: samples beyond.]) <fig3>

#figure(placement: top, scope: "parent", kind: table, caption: [KIV-2 copy number against both assembled haplotypes. Errors in copies; within 1 and 2: samples with an absolute error of at most one or two copies; interval covers: samples whose truth lies in the 95 % interval of lpa-wgs.], «table_cn») <tab1>

== Alleles
The two alleles of _LPA_ can carry very different numbers of KIV-2 copies. lpa-wgs uses 580 31-mers that cover nearly all KIV-2 copies of some haplotypes and are missing in others; when their counts form two groups with enough support, it reports the copies of each allele. This was the case for «chk_split» of «chk_n» check samples, with a mean absolute error of the smaller allele of «chk_split_mae» copies («chk_split_w2» within two copies). For the other samples it reports no split.

== Genotypes
Each read votes for the reference or the alternative allele of a variant by the 31-mers it shares with either; a binomial model on the votes gives the genotype and a quality, and genotypes below quality 20 are reported as uncertain. On the check samples, «chk_gt_right» of «chk_gt_n» genotypes were right and «chk_gt_wrong» wrong. KILDA calls a carrier when one alternative 31-mer is seen; that rule was wrong in «chk_k_wrong» of «chk_k_gt» calls.

== Lower sequencing depth
A fixed pseudo-random part of the read pairs was kept for about 15×, 10× and 5× (@fig4). The mean absolute error of lpa-wgs on the check samples rose to «x15_mae», «x10_mae» and «x5_mae» copies (KILDA «x15_k_mae», «x10_k_mae» and «x5_k_mae»); the interval covered the truth in «x15_ci», «x10_ci» and «x5_ci» of «chk_n». No genotype was wrong at any depth; at 5×, «x5_gt_unc» of «x5_gt_n» were uncertain.

#figure(placement: top, scope: "parent", image("fig4.svg", width: 100%), caption: [*Lower depth.* Mean absolute error of the KIV-2 copy number on the check samples at 30× and after keeping a fixed half, third and sixth of the read pairs; both programs on the same reads. Lines: 95 % interval of the mean (1.96 standard errors over the «chk_n» samples).]) <fig4>

== Other inputs
On three 1000 Genomes phase 3 alignments on GRCh37 [@kgp3] (4-7×, 100-bp reads, window only), the mean absolute error was «g37_mae» copies, the interval covered the truth in «g37_ci» of «g37_n», and «g37_gt_wrong» genotypes were wrong. «wg_par» A CRAM and a BAM of the same reads give the same result.

== Run time
«timing_par»

= Discussion
The KIV-2 block is a tandem of nearly identical repeats, so the number of copies can only be read from the depth. lpa-wgs counts the 31-mers that occur in every KIV-2 copy of GRCh38 and of the development assemblies, including those with no read, and divides by the depth of single-copy 31-mers of the same gene; 31-mers that also occur elsewhere in GRCh38 are left out, so that whole-genome reads from other places do not add to the count. With these choices the estimate has no bias against the truth, and the remaining error comes mostly from the uneven depth along the gene, which is also what the interval is built from.

KILDA counts fewer copies than the truth on the same reads. The difference is systematic, which points to its normalisation rather than to the data. The genotypes of lpa-wgs were right for all known alleles at every depth; the carrier rule of KILDA, one alternative 31-mer, turns single sequencing errors into carriers.

= Limitations of the study
The truth comes from assemblies of the HPRC and HGSVC samples, mostly from the 1000 Genomes populations; other populations and other sequencing platforms were not measured. The allele split works only for haplotypes whose KIV-2 copies differ at the marker 31-mers, which leaves more than half of the samples without a split. One development sample, HG01891, is estimated 6.0 copies above its assembly (59.0 against 53), which was not resolved. lpa-wgs reports copies and variants, not the Lp(a) level, which also depends on other variants and on non-genetic factors and needs a blood test. The samples are not independent draws of the population, so the numbers describe these samples.

= Methods
== Panel
The program carries the GRCh38 window chr6:160 450 000-160 700 000. At every start it derives the canonical 31-mers that occur exactly six times in the window with a spacing of 5.0-6.0 kb (one in each KIV-2 copy of GRCh38; 2737 after the genome filter), of these the 1977 core 31-mers, the 31-mers that occur once in _LPA_ outside the KIV-2 block (normalisation), and for each variant the reference and alternative 31-mers that cover it. 31-mers that also occur elsewhere in GRCh38 with its ALT, decoy and HLA contigs are left out. A core 31-mer has the most frequent count of the KIV-2 31-mers, the number of copies, in at least 80 % of the 156 development haplotypes; the other 760 are missing in some copies of many haplotypes.

== Copy number and interval
Each core 31-mer occurs once in every KIV-2 copy, so its count is the number of copies of both chromosomes times the depth of one chromosome. The KIV-2 copy number is 2 × the mean count of the core 31-mers, zeros included, divided by the mean count of the normalisation 31-mers and by 1.033. The factor is the median depth of a core 31-mer per assembled copy in the development samples: a sample lacks normalisation 31-mers through its own variants, 2.5 % per assembled haplotype on average. Version 0.1.0 used all 2737 KIV-2 31-mers without the factor (0.75 copies on the check samples). The interval is 1.96 × the copy number × the coefficient of variation of the normalisation depth between 10-kb blocks of _LPA_ with at least 2000 31-mers.

== Allele split
For each of the 580 marker 31-mers, the fraction of the KIV-2 copies it covers is its count over the KIV-2 depth. Fractions between 0.08 and 0.92 are grouped around a split p and 1 − p, p from 0.08 to 0.50, within ±0.03; the best split needs at least 40 markers in its weaker group, and the smaller allele is p × the copy number.

== Truth and evaluation
For each haplotype the contig spanning chr6:160 525 000-160 685 000 was cut from the assembly; the KIV-2 copies are the most frequent count of the six-copy 31-mers in it, and the variant alleles are the bases between exact 20-mer flanks. The 223 HPRC samples with a 30× genome of the 1000 Genomes Project were split into «dev_n» development and «chk_n» check samples as for kir-wgs; every change was decided on both. The unseen set are 57 samples of the Human Genome Structural Variation Consortium (HGSVC3) [@hgsvc] that are not among the HPRC samples. lpa-wgs and KILDA (commit 74075935, jellyfish 2.3.1, with its own k-mer files) ran on the same reads: the _LPA_ window and the unmapped reads of the 1000 Genomes CRAM. All numbers in this report are produced by `lpa-wgs-validate` from the files under `validation/results`.

= Resource availability
*Lead contact:* Peter Jungwirth, PJ Labs (info\@pjlabs.dev).

*Materials availability:* This study did not generate new materials.

*Data and code availability:* The source code of lpa-wgs and lpa-wgs-validate, the sample lists, the truth and all result tables are available at https://github.com/pjlabsdev/lpa-wgs under the MIT licence (DOI «doi»). The HPRC and HGSVC assemblies and the 1000 Genomes alignments are public.

= Acknowledgements
The author thanks the Human Pangenome Reference Consortium, the Human Genome Structural Variation Consortium and the 1000 Genomes Project for making their data available, and the authors of KILDA for their program.

= Declaration of interests
The author declares no competing interests.

= References
«refs»
