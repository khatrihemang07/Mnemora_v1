#!/bin/bash
# state.sh : prints md5 of tab-bar crop of current window
S=/private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/cb027674-1e35-418d-95cd-e4085dd65ae6/scratchpad
W=$($S/bin/ev win 13040 | head -1 | cut -d' ' -f1)
screencapture -l $W -o -x $S/shots/_cur.png
sips --cropToHeightWidth ${H:-90} ${WD:-1200} --cropOffset ${OY:-100} ${OX:-180} $S/shots/_cur.png --out $S/shots/_crop.png >/dev/null
md5 -q $S/shots/_crop.png
