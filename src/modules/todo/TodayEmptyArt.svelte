<!--
  TodayEmptyArt: the drawing on Today when nothing is due: a pale mug with a sleepy face in front of
  a sage vase of leaves, a few berries, a wisp of steam and a tick. Flat shapes in Mnemora tokens
  only (Todo hue, warning, Journal hue, ink and surfaces mixed with color-mix). `light-dark()` picks
  a pale paper from the surface in light themes and from the ink in dark ones, so the mug and vase
  stay light on a dark page and still read on a light one. Decorative, hidden from screen readers.
-->
<script lang="ts"></script>

<svg
  viewBox="0 0 220 180"
  class="art block h-auto w-[min(48vw,14rem)]"
  aria-hidden="true"
  focusable="false"
>
  <!-- steam, behind the mug -->
  <path class="steam" d="M78 108 C60 96 84 88 78 74 C74 64 86 58 92 66 C96 76 82 86 92 96 C96 102 92 108 78 108Z" />
  <!-- leaves and stems, behind the vase -->
  <path class="leaf-back" d="M142 72 C128 58 124 40 134 24 C146 36 150 56 142 72Z" />
  <path class="leaf-front" d="M146 72 C138 50 150 26 174 12 C180 36 168 60 146 72Z" />
  <path class="leaf-front" d="M150 72 C160 58 176 52 192 54 C188 66 170 74 150 72Z" />
  <g class="stem">
    <path d="M144 72 C140 54 134 42 128 30" />
    <path d="M143 72 C138 64 128 58 124 54" />
  </g>
  <circle cx="128" cy="26" r="6" class="berry-yellow" />
  <circle cx="117" cy="16" r="4" class="berry-yellow" />
  <circle cx="123" cy="52" r="3.5" class="berry-red" />
  <!-- vase -->
  <path class="vase" d="M130 72 H164 C165 92 174 102 174 124 L172 158 H106 L104 124 C104 102 129 92 130 72Z" />
  <ellipse class="vase-rim" cx="147" cy="72" rx="17" ry="3.2" />
  <path class="vase-line" d="M120 112 C118 128 120 142 122 154" />
  <!-- mug, in front -->
  <path class="handle" d="M44 116 C16 110 14 152 54 150" />
  <path class="mug" d="M42 106 H126 C126 142 118 166 84 166 C50 166 42 142 42 106Z" />
  <ellipse class="mug-rim" cx="84" cy="106" rx="42" ry="5" />
  <g class="face">
    <path d="M62 130 q6 5 12 0" />
    <path d="M92 130 q6 5 12 0" />
    <path d="M78 144 q5 3 10 0" />
  </g>
  <!-- tick in a dim circle -->
  <circle class="tick-dot" cx="36" cy="72" r="12" />
  <path class="tick" d="M30 72 l5 5 l9 -10" />
</svg>

<style>
  /* Mixes run in oklab: in oklch an achromatic base (white, ink) makes the hue sweep and turns teal lavender. */
  .art {
    --paper: light-dark(var(--surface), var(--ink));
    --cream: color-mix(in oklab, var(--warning) 14%, var(--paper));
    --sage: color-mix(in oklab, var(--hue-todo) 30%, var(--cream));
    --sage-deep: color-mix(in oklab, var(--hue-todo) 55%, light-dark(var(--surface-2), var(--muted)));
    --edge: color-mix(in oklab, var(--ink) 16%, var(--cream));
  }
  .mug {
    fill: var(--cream);
    stroke: var(--edge);
    stroke-width: 1;
  }
  .mug-rim {
    fill: color-mix(in oklab, var(--cream) 92%, var(--ink));
  }
  .handle {
    fill: none;
    stroke: var(--sage-deep);
    stroke-width: 7;
    stroke-linecap: round;
  }
  .vase {
    fill: var(--sage);
  }
  .vase-rim {
    fill: color-mix(in oklab, var(--sage) 88%, var(--ink));
  }
  .vase-line {
    fill: none;
    stroke: color-mix(in oklab, var(--paper) 55%, var(--sage));
    stroke-width: 2;
    stroke-linecap: round;
  }
  .leaf-front {
    fill: var(--sage-deep);
  }
  .leaf-back {
    fill: color-mix(in oklab, var(--sage-deep) 70%, var(--cream));
  }
  .stem {
    fill: none;
    stroke: var(--sage-deep);
    stroke-width: 1.5;
    stroke-linecap: round;
  }
  .steam {
    fill: var(--sage-deep);
    opacity: 0.5;
  }
  .berry-yellow {
    fill: var(--warning);
  }
  .berry-red {
    fill: var(--hue-journal);
  }
  /* Dark ink on the cream mug in light themes, the dark surface in dark ones: about 4:1 either way. */
  .face {
    fill: none;
    stroke: color-mix(in oklab, light-dark(var(--ink), var(--surface)) 78%, var(--cream));
    stroke-width: 2;
    stroke-linecap: round;
  }
  .tick-dot {
    fill: color-mix(in oklab, var(--ink) 18%, transparent);
  }
  .tick {
    fill: none;
    stroke: var(--hue-todo);
    stroke-width: 3;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
