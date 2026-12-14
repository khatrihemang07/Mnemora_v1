import { DEFAULT_VIEW, sameView, type TodoView, viewLabel } from './views';

/**
 * The view Todo is showing. Todo is one route, so the view is state here, kept for the session:
 * a fresh launch opens Today, coming back from the Journal keeps the place.
 */
class TodoNav {
  view = $state.raw<TodoView>(DEFAULT_VIEW);

  /** Bumped to ask the page to scroll to its top (the phone's Todo tab, tapped again). */
  topRequests = $state(0);

  /**
   * The view a page was opened from (Today, Upcoming...), while a page opened by a link inside the
   * app is showing: its header shows ← and Back returns here. Any other navigation clears it.
   */
  origin = $state.raw<TodoView | null>(null);

  go(view: TodoView) {
    this.view = view;
    this.origin = null;
  }

  /** Opens `view` as a step forward from the current one, so ← and Back can return. */
  openFromHere(view: TodoView) {
    if (sameView(this.view, view)) return;
    if (this.origin && sameView(this.origin, view)) return this.go(view);
    const from = this.origin ?? this.view;
    this.view = view;
    this.origin = from;
  }

  /** The page header's ← while an origin is set: its accessible name and what it does. */
  get backControl(): { label: string; onclick: () => void } | undefined {
    const from = this.origin;
    if (!from) return undefined;
    return {
      label: from.kind === 'smart' ? `Back to ${viewLabel(from.id)}` : 'Back',
      onclick: () => void this.back(),
    };
  }

  /** Returns to the origin. False when there is none. */
  back(): boolean {
    const to = this.origin;
    if (!to) return false;
    this.go(to);
    return true;
  }

  /** Back to Today at the top of the page: the Todo tab tapped while already in Todo. */
  home() {
    this.go(DEFAULT_VIEW);
    this.topRequests += 1;
  }
}

export const todoNav = new TodoNav();
