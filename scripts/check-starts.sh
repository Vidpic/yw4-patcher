#!/bin/sh
# Fails if the program ends or crashes within 15 seconds after the start.
code=0
timeout 15 "$1" || code=$?
[ "$code" = 124 ] || { echo "$1 ended with $code"; exit 1; }
echo "$1 starts"
