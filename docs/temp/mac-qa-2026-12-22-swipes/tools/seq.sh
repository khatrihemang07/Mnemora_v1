#!/bin/bash
# seq.sh name : stroke in background, 5 back-to-back shots, prints ms timestamps
S=/private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/cb027674-1e35-418d-95cd-e4085dd65ae6/scratchpad
W=$($S/bin/ev win 8418 | head -1 | cut -d' ' -f1)
$S/e.sh short x $2 0 30 &
for i in 1 2 3 4 5; do screencapture -l $W -o -x $S/shots/$1-$i.png; python3 -c "import time;print($i, int(time.time()*1000)%100000)"; done
wait
