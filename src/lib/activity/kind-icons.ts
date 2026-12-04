import type { Component } from 'svelte';
import History from '~icons/lucide/history';
import Layers from '~icons/lucide/layers';
import { declaredKindIcon, moduleTile } from './modules';

type Icon = Component<{ class?: string }>;

/**
 * The glyph of a kind of row: the one its Module declared in its manifest (`activityKinds`), or
 * History for a kind nobody declared.
 */
export const kindIcon = (module: string, kind: string): Icon =>
  declaredKindIcon(module, kind) ?? History;

/** The glyph of a Module's tile in a History: its manifest's icon. */
export const moduleIcon = (module: string): Icon => moduleTile(module) ?? History;

/** The glyph of a folded burst. */
export const BurstIcon: Icon = Layers;
