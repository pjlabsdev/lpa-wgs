# Error codes

Every way a run of lpa-wgs can end with an error has a stable code. The message on the screen and the run log name the code; here is what it means and what to do.

## LW-E001

**Wrong command line.** Cause: too few arguments or an unknown option. What to do: run lpa-wgs without arguments to see the usage lines, or use the start file.

## LW-E010

**Input file not found.** Cause: a FASTQ, BAM, CRAM or reference path does not exist. What to do: check the path; paths with spaces must be quoted.

## LW-E011

**Input file empty.** Cause: a file of size 0, often an interrupted download or copy. What to do: copy or download the file again.

## LW-E012

**Input is a folder.** Cause: a folder was given where a file is expected. What to do: give the file inside the folder.

## LW-E013

**Index missing.** Cause: a BAM or CRAM file needs its index (.bai, .csi or .crai) next to it. What to do: create it with: samtools index FILE.

## LW-E014

**Input damaged.** Cause: the BAM or CRAM file is not valid or ends early (truncated download, failing disk). What to do: check the file with samtools quickcheck and copy it again.

## LW-E015

**Input not readable.** Cause: reading failed again after all retries (disconnected drive, network share gone). What to do: reconnect the drive or copy the input to a local disk; LPA_IO_RETRIES sets the number of retries.

## LW-E016

**FASTQ format error.** Cause: a record is malformed, or the two FASTQ files do not hold the same pairs in the same order. What to do: give the R1 and R2 files of the same run; check them with a FASTQ validator.

## LW-E017

**Reference needed for this CRAM.** Cause: the CRAM was compressed against a reference whose LPA part is not built into lpa-wgs (neither GRCh38 nor GRCh37), or a read needs reference bases outside the built-in window, or the given reference FASTA or its .fai is missing. What to do: give the reference FASTA the CRAM was made with as last argument and create its index with samtools faidx.

## LW-E018

**Too few reads of the LPA gene.** Cause: the single-copy part of LPA has (almost) no reads: wrong input, a targeted panel without LPA, or a very low depth. What to do: give whole-genome reads, or BAM/CRAM that contain chromosome 6 around LPA.

## LW-E019

**Unknown reference build.** Cause: the BAM/CRAM header has no chromosome 6 of GRCh38 or GRCh37 length. What to do: give reads aligned to GRCh38 or GRCh37, or FASTQ.

## LW-E020

**Results cannot be written.** Cause: the output folder does not exist or is read-only, or the disk is full. What to do: choose a writable folder with free space as OUTPREFIX.

## LW-E021

**Result file unreadable.** Cause: the JSON given to lpa-wgs html, report or diag is missing or not an lpa-wgs result. What to do: give the PREFIX.json written by a run.

## LW-E099

**Internal error.** Cause: a state the program does not expect (a bug). What to do: send the diagnostic package (lpa-wgs diag PREFIX) with a description to the issue tracker.
