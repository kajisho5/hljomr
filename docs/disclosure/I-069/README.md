# Resuming a Zenodo draft

**HLJOMR · I-069 · 31 December 2026 JST**

The [first cello submission](https://github.com/kajisho5/hljomr/actions/runs/52913293410) stopped during the license check after draft creation. A draft does not establish a public DOI. The [100 instrument collection](https://doi.org/10.5281/zenodo.25823373) remains available.

Zenodo's [license map](https://github.com/zenodo/zenodo-rdm/blob/master/legacy/zenodo_legacy/data/legacy_to_rdm_map.json) includes two spellings for Apache-2.0. The publisher accepts `apache2.0` and `apache-2.0` as strings or in an ID field. It rejects `apache`, Apache-1.0 and other licenses. The [legacy serializer](https://github.com/zenodo/zenodo-rdm/blob/master/site/zenodo_rdm/legacy/serializers/schemas/legacyjson.py) can return `unsubmitted` for a new draft. Only unsubmitted records with matching metadata are eligible for file upload. The publisher waits for confirmation after submitting and never retries a write automatically.

Run `python3 tools/test_zenodo.py` followed by `python3 tools/zenodo_register.py`. The new response fixture failed before this change. All eight simulated tests now pass. The [I-068 inventory](../I-068/files.csv) remains unchanged. No model parameters changed. A successful API response and a public record must still be checked for each instrument.
