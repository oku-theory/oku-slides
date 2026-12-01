#!/bin/sh
# A judge that never answers: `replay` must kill it at its timeout. Not `exec`, so the
# group kill, not a kill of this shell alone, is what stops the `sleep`.
sleep 600
