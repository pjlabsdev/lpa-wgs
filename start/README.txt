lpa-wgs: LPA KIV-2 copy number and Lp(a) variants from whole-genome sequencing. Research use only.

Start
  macOS    double-click lpa-wgs-start.command
           (first time: System Settings > Privacy & Security > "Open Anyway")
  Linux    ./lpa-wgs-start.command in a terminal
  Windows  double-click lpa-wgs-start.bat

Drag a BAM, CRAM or FASTQ (R1) into the window. Nothing has to be set up first: the LPA panel is
built into the program. The results go to Downloads/lpa-wgs-<sample>:
  <sample>.html          result page, German and English
  <sample>.tsv, .json    KIV-2 copies (both chromosomes and, where possible, each allele),
                         genotypes of rs10455872, rs3798220 and rs41272114
  <sample>.report.json   report part for Genome
  <sample>.log.txt       run log

By hand:
  lpa-wgs SAMPLE.bam OUT/SAMPLE 8
  lpa-wgs SAMPLE.cram OUT/SAMPLE 8 GRCh38.fa
  lpa-wgs R1.fq.gz R2.fq.gz OUT/SAMPLE

Manual: https://github.com/pjlabsdev/lpa-wgs/tree/main/docs/manual
