#!/bin/bash
S=/private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/cb027674-1e35-418d-95cd-e4085dd65ae6/scratchpad
W=$($S/bin/ev win 8418 | head -1 | cut -d' ' -f1)
screencapture -l $W -o $S/shots/$1.png
sips -Z 640 $S/shots/$1.png --out $S/shots/s-$1.png >/dev/null
