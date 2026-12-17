/**
 * The seam for opening Todo's floating Quick add from another Module (Modules may not import each
 * other): "open Quick add with this text and tell me which Task it added". The AI's "Make it a
 * Task" uses it so the Task is made in the real box: its words, List, day and priority recognised
 * as anywhere else. Todo's host mounts for as long as Todo is on and takes the request; where Todo
 * is off nothing is hosted and `open` says so, so the caller can do something else.
 */
export interface QuickAddRequest {
  /** What the box starts with (the caret at its end). */
  text: string;
  /** The change-log source the Task is marked with, such as `next:reflection/day/2026-12-16`. */
  source: string;
  /** The Task was added (the box has closed): its id. Not called when the box is closed without adding. */
  onadded: (task: { id: string; title: string }) => void;
}

class QuickAddRequests {
  /** A Quick add host is mounted. */
  hosted = $state(false);
  /** The request the host has not taken yet. */
  pending = $state<QuickAddRequest | null>(null);

  /** Asks the host to open the box; false when there is none (Todo is off). */
  open(request: QuickAddRequest): boolean {
    if (!this.hosted) return false;
    this.pending = request;
    return true;
  }

  /** The host takes the request: it is handed over once. */
  take(): QuickAddRequest | null {
    const request = this.pending;
    this.pending = null;
    return request;
  }
}

export const quickAddRequests = new QuickAddRequests();
