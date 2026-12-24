#!/bin/sh
# Fails if the Windows program needs the Visual C++ runtime, which not every PC has.
set -e
[ -f "$1" ] || { echo "no file $1"; exit 1; }
if grep -aiqE '(vcruntime|msvcp)[0-9_]+\.dll' "$1"; then
  echo "$1 needs the Visual C++ runtime"
  exit 1
fi
echo "$1 runs without an installation"
