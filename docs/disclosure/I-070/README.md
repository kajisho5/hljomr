# Recovering from interrupted Zenodo submissions

**HLJOMR · I-070 · 31 December 2026 JST**

The [cello](https://doi.org/10.5281/zenodo.25823573) is independently citable within the [I-067 collection](https://doi.org/10.5281/zenodo.25823373). Its upload timed out before confirmation. A later run recovered the same draft. For accordion the [read following publication](https://github.com/kajisho5/hljomr/actions/runs/52914863571) returned HTTP 500. The [next run](https://github.com/kajisho5/hljomr/actions/runs/52915057450) found the same record published as [10.5281/zenodo.25823780](https://doi.org/10.5281/zenodo.25823780), then reported HTTP 504 while uploading alto flute.

A lost response leaves the server state uncertain. The [publisher](../../../tools/zenodo_register.py) retries transient reads up to three times. It checks the draft after an interrupted upload and reads back publication state after an interrupted submission. It never repeats a write automatically. It preserves receipts for confirmed records, reports unresolved codes and stops on repeated failures or a metadata or file mismatch. Before a new run, check the account for pending or duplicate deposits and follow the [recovery guide](../I-068/).

The previous implementation failed a simulated timeout. Run `python3 tools/test_zenodo.py` to reproduce the ten offline checks, including lost upload and publication responses. Run `python3 tools/zenodo_register.py` to validate all 100 software packages against the original inventory without submitting. No signal processing, package contents or previous publications changed. Live registration and public indexing still require separate confirmation per instrument.
