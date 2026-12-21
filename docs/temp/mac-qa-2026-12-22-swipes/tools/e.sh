#!/bin/bash
# e.sh <cmd> [axis sign alt extra]   at window centre
S=/private/tmp/claude-501/-Users-mandalorian-Documents-Code-Mnemora-v1/cb027674-1e35-418d-95cd-e4085dd65ae6/scratchpad
CX=${CX:-2420}; CY=${CY:-410}
c=$1; shift
$S/bin/ev $c $CX $CY "$@"
