# Output

## PREFIX.tsv

One header line and one line per sample: `sample`, `kiv2_copies`, `kiv2_low95`, `kiv2_high95`,
`norm_depth`, `kiv2_smaller_allele`, `kiv2_larger_allele` (NA when the copies cannot be split; both
columns are missing with `LPA_ALLELES=0`), then per variant `rsID` (0/0, 0/1, 1/1 or uncertain),
`rsID_ref`, `rsID_alt` (reads whose 31-mers at the site are mostly reference or alternative;
with `LPA_GT_READS=0` the median 31-mer counts) and `rsID_gq` (quality).

## PREFIX.json (schema genome.lpa.v1)

| Field | Meaning |
|---|---|
| `schema`, `tool`, `version` | `genome.lpa.v1`, `lpa-wgs`, program version |
| `sample`, `input`, `read_pairs` | name from the prefix, input files, read pairs counted |
| `kiv2` | `kiv2` (diploid copies), `low`, `high` (95 %), `norm_depth`, `kiv2_depth`, `block_cv` |
| `kiv2_alleles` | `smaller`, `larger` (copies), `support` (markers in the weaker peak), or null |
| `variants` | per variant `id`, `pos_grch38`, `refb`, `alt`, `ref_depth`, `alt_depth`, `call`, `alt_alleles`, `quality`, `effect` |
| `seconds` | run time |

## PREFIX.report.json and PREFIX.html

The report part (schema genome.report.v1) and the result page, both built from PREFIX.json; see
[report](report.md).
