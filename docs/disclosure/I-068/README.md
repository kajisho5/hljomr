# Citing the 100 instruments

**HLJOMR · I-068 · 31 December 2026 JST**

Shogo Kajiyama (2026). *HLJOMR — Physical models of 100 musical instruments*. Version hljomr-research-i067. Zenodo. [10.5281/zenodo.25823373](https://doi.org/10.5281/zenodo.25823373).

For one instrument, add its [ID and path](../I-067/instruments.md). For example, specify VCL and `instruments/cello/voice.rs` for the cello. The [DataCite record](https://api.datacite.org/dois/10.5281/zenodo.25823373) identifies the [release](https://github.com/kajisho5/hljomr/releases/tag/hljomr-research-i067). It is a version of [10.5281/zenodo.25822863](https://doi.org/10.5281/zenodo.25822863). Cite [10.5281/zenodo.25822864](https://doi.org/10.5281/zenodo.25822864) only for the earlier Nocturne Response 0.1.0 snapshot.

## Individual software deposits

This study prepares 100 separate software packages derived from [2c99ceb](https://github.com/kajisho5/hljomr/tree/2c99ceba216f56f7b630cd520fa674821410dced). Each has model-specific code or parameters, dependencies, reference measurements, instructions and notices. PNO focuses on piano physics. The entire collection contains the plugin research. Each metadata file relates the component to the archived collection through DataCite's IsPartOf relation. The [inventory](files.csv) identifies the packages and metadata by SHA-256. It contains no reserved or inferred component DOIs.

Run these commands from a full Git clone with Python 3.12. The first command checks the inventory. The second writes the packages to a new directory. Neither contacts Zenodo.

```sh
python3 tools/zenodo_register.py
python3 tools/zenodo_pack.py /tmp/hljomr-components
python3 tools/test_zenodo.py
```

In each of the 98 single-note archives, run `python3 verify.py` after extraction. All 392 reference signal hashes matched on Linux. We also compared the piano and violin implementation and measurement files to the previously tested subsets, covering eight piano pairs and 372 violin strokes. Unused model variants may produce compiler warnings. These checks measure reproducibility on this toolchain.

## Registration and recovery

The [manual workflow](../../../.github/workflows/instrument-dois.yml) checks packages without a credential by default. Only a maintainer running the publish action on main can use this workflow to register records. Store the Zenodo account's token in the repository Actions secret ZENODO_TOKEN with deposit:write and deposit:actions. Use the owner account that contains the collection. Never commit a token. Review [Zenodo terms](https://about.zenodo.org/terms/) and the [API](https://developers.zenodo.org/) before publication.

Use one instrument code first. Verify the returned version DOI in DataCite, then choose ALL for the remaining records. The publisher checks for existing titles, stops on conflicts, validates uploads and records confirmed DOI responses in published.csv. Download this report from the workflow run. A reserved number is not a published DOI. After a timeout, check the Zenodo uploads list for pending or duplicate drafts before resuming. Avoid concurrent external uploads. Preserve existing records and issue a correction if needed. The workflow never deletes a deposit or creates a new version of an existing record.

The seven offline tests used simulated responses. No component DOI was confirmed at the time of this study. The Zenodo collection record is independently verifiable. No DSP changes were made.
