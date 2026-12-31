# Checking titles and DOI resolution

**HLJOMR · I-072 · 31 December 2026 JST**

Zenodo reported [accordion](https://zenodo.org/records/25823780) as published with the expected file. At 15:46 JST its individual DOI returned HTTP 404 at both DataCite and doi.org. The [parent entry](https://doi.org/10.5281/zenodo.25823779) already listed the version. This is why a deposit receipt and a working citation are checked separately.

The [registration run](https://github.com/kajisho5/hljomr/actions/runs/52916347690) also stopped when the oboe d’amore draft returned a different title. The original strict check failed on a simulated encoded apostrophe. For title comparison we now decode HTML character references, normalize Unicode to NFC and treat a right single quotation mark and an ASCII apostrophe as equivalent. The full name and code must still match. The original archive and proposed metadata are unchanged.

For an unresolved accordion DOI, the manual workflow provides a separate action restricted to ACC and the existing record 25823780. Check DataCite first. Only if the version is still missing, use the [Zenodo edit and publish operations](https://developers.zenodo.org/) once with no file or metadata updates. The [InvenioRDM publication component](https://github.com/inveniosoftware/invenio-rdm-records/blob/master/invenio_rdm_records/services/components/pids.py) schedules identifier registration or updates on publication. This does not guarantee successful synchronization. Check the public record, its file digest and DataCite again. Inspect any unfinished edit before further action. Never create a replacement DOI to repair a resolver.

Fourteen simulated checks passed with `python3 tools/test_zenodo.py`. The new cases reject changed instrument IDs, a different record and altered metadata. The 100 original packages passed `python3 tools/zenodo_register.py`. No DSP changes. Live results remain to be checked.
