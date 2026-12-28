#!/bin/sh
set -eu
sh tools/build-hosts.sh
tools/target/release/check-vst
