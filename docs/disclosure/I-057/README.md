# Listening to the instrument models

31 December 2026 (JST) · I-057 · [Research records](../)

Start with the [flute and clarinet comparison](../../../README.md#hear-the-difference). Both play middle C, so you can focus on the character of the sound. The [catalog](../../../instruments/) gives the names you can use in the terminal. The [piano guide](../../../instruments/piano/) includes a pedal example.

## What changed

The main guides now open in English. The piano studies have English introductions to the original Japanese notes. Earlier research records are preserved so readers can check the published versions. The synthesis code, settings and measurements are unchanged.

## How we checked the guides

We ran the flute, clarinet and piano examples on Linux with ffplay using a virtual audio output. We checked the local file links and corrected the source link in study 1527. Running the measurement script on the same 392 reference renders reproduced [the previous results](../I-056/results.csv) after the catalog translation. A virtual device cannot verify what a listener hears through speakers.

## Publication history

The [GitHub records](publications.json) list the public pull requests, creation and merge times in UTC, source commits and manifests for [the first 98 models](https://github.com/kajisho5/hljomr/pull/60) and [the revised models](https://github.com/kajisho5/hljomr/pull/61). These times describe GitHub events. They do not establish the earliest date of public availability.
