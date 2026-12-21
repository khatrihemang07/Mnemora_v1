<!--
  AttachmentChip: a file as one line: icon (or a small picture) · name · size. Three uses: a file
  Attachment in a strip (tap opens it), a pending file above the send row (✕ takes it off; a failed
  one shows `error` under its name in the danger tone and is not sent), and an Attachment being
  edited out (✕). `arrived` false greys it: the file has not come from the other device yet.
-->
<script lang="ts">
  import type { Component } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import Archive from '~icons/lucide/archive';
  import AudioLines from '~icons/lucide/audio-lines';
  import Cloud from '~icons/lucide/cloud';
  import File from '~icons/lucide/file';
  import FileText from '~icons/lucide/file-text';
  import Film from '~icons/lucide/film';
  import Image from '~icons/lucide/image';
  import LoaderCircle from '~icons/lucide/loader-circle';
  import X from '~icons/lucide/x';
  import { type FileKind, fileKind, formatSize } from '../attachments/format';

  interface Props extends Omit<HTMLButtonAttributes, 'children'> {
    name: string;
    mime: string | null;
    size: number | null;
    /** A small picture in place of the icon (a pending image). */
    picture?: string | null;
    arrived?: boolean;
    /** Still being read into the store. */
    busy?: boolean;
    /** Why it will not be sent. */
    error?: string | null;
    onremove?: () => void;
    class?: string;
  }
  let {
    name,
    mime,
    size,
    picture = null,
    arrived = true,
    busy = false,
    error = null,
    onremove,
    class: cls = '',
    ...rest
  }: Props = $props();

  const ICONS: Record<FileKind, Component<{ class?: string }>> = {
    image: Image,
    pdf: FileText,
    text: FileText,
    audio: AudioLines,
    video: Film,
    archive: Archive,
    file: File,
  };
  const Icon = $derived(ICONS[fileKind(mime ?? '', name)]);
</script>

<span
  class="inline-flex max-w-full min-w-0 items-stretch rounded-md border bg-surface-2 {error ? 'border-danger' : 'border-line'} {arrived ? '' : 'opacity-60'} {cls}"
>
  <button
    type="button"
    {...rest}
    class="flex min-h-11 min-w-0 flex-1 cursor-pointer items-center gap-2 py-1 pr-2 pl-2 text-left text-sm text-ink"
  >
    {#if picture}
      <img src={picture} alt="" draggable="false" class="size-8 shrink-0 rounded-sm object-cover" />
    {:else if busy}
      <LoaderCircle class="size-5 shrink-0 animate-spin text-muted" />
    {:else}
      <Icon class="size-5 shrink-0 text-muted" />
    {/if}
    <span class="min-w-0">
      <span class="block truncate">{name}</span>
      {#if error}
        <span class="block text-xs text-danger">{error}</span>
      {:else if size !== null}
        <span class="flex items-center gap-1 text-xs text-muted tabular-nums">
          {formatSize(size)}{#if !arrived}<Cloud class="size-3" />{/if}
        </span>
      {/if}
    </span>
  </button>
  {#if onremove}
    <button
      type="button"
      aria-label="Remove {name}"
      onclick={onremove}
      class="grid min-w-9 cursor-pointer place-items-center rounded-r-md text-muted hover:bg-hover hover:text-ink"
    >
      <X class="size-4" />
    </button>
  {/if}
</span>
