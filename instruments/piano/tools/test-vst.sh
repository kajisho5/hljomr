#!/bin/sh
set -eu
# Build the host ABI separately. Only the plug-in uses VOLUND's custom Linux startup.
lib=nocturne-lab/build/libvolund_host.rlib
rustc --edition=2024 --crate-type rlib --crate-name volund --cfg volund_windowless private-core/src/lib.rs -o "$lib"
rustc --edition=2024 -O --extern "volund=$lib" tools/vst.rs -o nocturne-lab/build/check-vst
nocturne-lab/build/check-vst
