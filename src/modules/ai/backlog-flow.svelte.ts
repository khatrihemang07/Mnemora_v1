import type { PeriodRef } from '../../lib/ipc/bindings';
import { needsConfirm } from './reflection-marks';

/**
 * The picker's "Make N missing": adds the periods to the Backlog, asking first when they would
 * take more than 40 requests. `confirming` shows the Dialog (with `estimate` in it); Make confirms,
 * Cancel drops it and adds nothing.
 */
export class BacklogFlow {
  confirming = $state(false);
  estimate = $state(0);
  #pending: PeriodRef[] = [];
  readonly #request: (periods: PeriodRef[]) => Promise<boolean>;
  readonly #done: (added: number) => void;

  /** `add` adds them to the Backlog (false when it failed); `done` hears how many were added. */
  constructor(add: (periods: PeriodRef[]) => Promise<boolean>, done: (added: number) => void) {
    this.#request = add;
    this.#done = done;
  }

  /** Adds `periods` to the Backlog at once, or asks first when `estimate` requests is a lot. */
  async ask(periods: PeriodRef[], estimate: number): Promise<void> {
    if (periods.length === 0) return;
    if (needsConfirm(estimate)) {
      this.#pending = periods;
      this.estimate = estimate;
      this.confirming = true;
      return;
    }
    await this.#submit(periods);
  }

  async confirm(): Promise<void> {
    const periods = this.#pending;
    this.cancel();
    if (periods.length > 0) await this.#submit(periods);
  }

  cancel(): void {
    this.confirming = false;
    this.#pending = [];
  }

  async #submit(periods: PeriodRef[]): Promise<void> {
    if (await this.#request(periods)) this.#done(periods.length);
  }
}
