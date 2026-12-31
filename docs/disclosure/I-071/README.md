# Resuming a long publication run

**HLJOMR · I-071 · 31 December 2026 JST**

The [first batch with read recovery](https://github.com/kajisho5/hljomr/actions/runs/52916347690) took several minutes for the first few new records. A 45-minute job could terminate during a write and before the receipts were saved. A query of the public DataCite index also returned different subsets at different times. Absence from a search result cannot establish that a record does not exist.

For a new run, review the previous workflow logs and the Zenodo account. Collect the record IDs from lines such as `VCL record 25823573 state done`, including IDs of drafts. Resolve any ambiguous new submissions before continuing. In the [manual workflow](../../../.github/workflows/instrument-dois.yml) enter space-separated pairs such as `VCL=25823573 ACC=25823780` in the optional **known** field. These are record IDs, never API keys or parent identifiers. The publisher checks selected IDs against the owner's deposits before writing. An absent or changed ID stops the run. The usual checks for conflicting titles, altered metadata and mismatched files still apply.

Confirmed records go into the report first. After 270 minutes the script stops starting new instruments. The 300-minute job allows time to finish an outstanding submission and retain the report. A hard cancellation can still interrupt this process. Check the service before resuming. No automatic write retry is enabled. A DOI in a draft does not count as a public record.

Run `python3 tools/test_zenodo.py` and `python3 tools/zenodo_register.py`. Twelve offline checks passed, including the new tests for checkpoint syntax, missing records and changed IDs. All 100 packages matched the [original inventory](../I-068/files.csv). No DSP code changed. The checkpoint tests use simulated responses. Verify the public version of each record independently.
