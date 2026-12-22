/** Showing what a toast, Quick add or the palette names, from whatever page is up. */

import type { ModuleContext } from '../../lib/router';
import { todoNav } from './nav.svelte';
import { taskSheet } from './task-sheet.svelte';
import type { TodoView } from './views';

/** Todo's page holds the Task sheet: from elsewhere it is navigated to. */
export function showTask(ctx: ModuleContext, id: string): void {
  if (ctx.isActive('/todo')) taskSheet.open(id);
  else ctx.navigate(`/todo?task=${encodeURIComponent(id)}`);
}

/** A List's name: shows the List, first leaving the Task modal if one is up. */
export function showList(ctx: ModuleContext, view: TodoView): void {
  taskSheet.leaveFor(() => {
    todoNav.go(view);
    if (!ctx.isActive('/todo')) ctx.navigate('/todo');
  });
}
