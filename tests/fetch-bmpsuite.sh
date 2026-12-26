#!/bin/sh
# Downloads the BMP Suite test images into tests/bmpsuite, from the copy that
# the Pillow project keeps.
set -eu
commit=bdb90fd209a0e2cbbb82f55c7d2edcd22a68ccdc
cd "$(dirname "$0")"
rm -rf bmpsuite
mkdir -p bmpsuite/g bmpsuite/q bmpsuite/b
trap 'rm -rf bmpsuite' EXIT
while read -r name _; do
    curl -fsSL -o "bmpsuite/$name" \
        "https://raw.githubusercontent.com/python-pillow/Pillow/$commit/Tests/images/bmp/$name"
done < bmpsuite.txt
trap - EXIT
