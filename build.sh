#!/usr/bin/env bash

set -xe

rustc -g -C panic=abort -C opt-level=3 -o yuv4mpeg2 src/main.rs
