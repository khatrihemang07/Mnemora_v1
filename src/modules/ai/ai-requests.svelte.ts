/**
 * What a key or a palette action asks the AI page to do: focus the question box, open the history,
 * or start a new Conversation. Held until the page takes it, so an action that navigates here first
 * still lands once the page has mounted.
 */
export type AiRequest = 'composer' | 'history' | 'new';

class AiRequests {
  pending = $state<AiRequest | null>(null);
  /** Text waiting to go into the question box of the new Conversation ("Ask about this"). */
  prefill = $state<string | null>(null);

  request(kind: AiRequest): void {
    this.pending = kind;
  }

  /** A new Conversation whose question box starts with `text`, focused. */
  askAbout(text: string): void {
    this.prefill = text;
    this.pending = 'new';
  }

  /** A question to send at once in a new Conversation ("Ask AI" on a Next item), and who hears which Conversation it started. */
  sendNow = $state<{ text: string; onstarted?: (conversationId: string) => void } | null>(null);

  /** A new Conversation whose first question is `text`, sent at once; `onstarted` gets its id. */
  askAndSend(text: string, onstarted?: (conversationId: string) => void): void {
    this.sendNow = { text, onstarted };
    this.pending = 'new';
  }

  /** Returns the question waiting to be sent and clears it. */
  takeSendNow(): { text: string; onstarted?: (conversationId: string) => void } | null {
    const waiting = this.sendNow;
    this.sendNow = null;
    return waiting;
  }

  /** Returns the waiting prefill and clears it. */
  takePrefill(): string | null {
    const text = this.prefill;
    this.prefill = null;
    return text;
  }

  /** Returns the waiting request and clears it. */
  take(): AiRequest | null {
    const kind = this.pending;
    this.pending = null;
    return kind;
  }
}

export const aiRequests = new AiRequests();
