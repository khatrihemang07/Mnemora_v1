<!--
  TodayEmptyArt: the drawing on Today when nothing is due: a mug with a sleepy face beside a vase of
  leaves, a few berries and a tick in the Todo hue. Flat shapes in Mnemora tokens only: the vase and mug take mixes
  of the text colour (so light and dark both read), the leaves and berries the Todo hue and the
  warning colour. Decorative, hidden from screen readers.
-->
<script lang="ts"></script>
<svg viewBox="0 0 160 130" class="h-32 w-40 text-ink" aria-hidden="true" focusable="false">
  <!-- leaves and berries -->
  <g stroke="var(--hue-todo)" stroke-width="2" stroke-linecap="round" fill="none">
    <path d="M96 62 C96 44 100 32 106 22" />
    <path d="M100 62 C108 48 118 40 126 38" />
  </g>
  <path d="M106 22 C96 24 92 14 96 6 C106 8 110 14 106 22Z" fill="var(--hue-todo)" />
  <path d="M126 38 C118 42 110 36 110 28 C120 28 126 32 126 38Z" fill="color-mix(in oklch, var(--hue-todo) 70%, var(--surface-2))" />
  <circle cx="84" cy="22" r="4" fill="var(--warning)" />
  <circle cx="90" cy="32" r="3" fill="color-mix(in oklch, var(--warning) 70%, var(--danger))" />
  <path d="M90 62 C86 50 86 40 88 34" stroke="var(--hue-todo)" stroke-width="2" stroke-linecap="round" fill="none" />
  <!-- vase -->
  <path d="M86 62 H112 C116 74 124 84 122 112 H78 C76 84 84 74 86 62Z" fill="color-mix(in oklch, currentColor 22%, var(--surface-2))" />
  <!-- mug -->
  <path d="M30 68 H82 V92 C82 106 72 114 56 114 C40 114 30 106 30 92Z" fill="color-mix(in oklch, currentColor 8%, var(--surface))" stroke="color-mix(in oklch, currentColor 35%, transparent)" stroke-width="2" />
  <path d="M30 76 H22 C14 76 14 94 28 94" fill="none" stroke="color-mix(in oklch, currentColor 35%, transparent)" stroke-width="3" stroke-linecap="round" />
  <ellipse cx="56" cy="68" rx="26" ry="5" fill="color-mix(in oklch, currentColor 14%, var(--surface))" />
  <!-- sleepy face -->
  <g stroke="color-mix(in oklch, currentColor 55%, transparent)" stroke-width="2" stroke-linecap="round" fill="none">
    <path d="M44 88 q4 3 8 0" />
    <path d="M62 88 q4 3 8 0" />
    <path d="M52 97 q5 4 10 0" />
  </g>
  <!-- tick -->
  <path d="M26 44 l7 7 l14 -16" fill="none" stroke="var(--hue-todo)" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" />
</svg>
