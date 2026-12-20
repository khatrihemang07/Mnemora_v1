import { invoke } from '@tauri-apps/api/core';
import type { AppError, StagedFile } from './bindings';

type Result = { status: 'ok'; data: StagedFile } | { status: 'error'; error: AppError };

/**
 * `attachment_import_bytes` is the one command with no generated binding: its bytes are the raw
 * IPC body (a JSON number array would make a 25 MB paste about 100 MB of JSON), which
 * tauri-specta cannot type. This is its typed wrapper. Name and clipboard type ride in the
 * `x-name` and `x-mime` headers, percent-encoded because a header value cannot hold any text.
 * Use it as `unwrap(attachmentImportBytes(...))`, like a generated command.
 */
export async function attachmentImportBytes(
  name: string,
  mime: string | null,
  bytes: Uint8Array,
): Promise<Result> {
  if (hook) return hook(name, mime, bytes);
  try {
    const data = await invoke<StagedFile>('attachment_import_bytes', bytes, {
      headers: { 'x-name': encodeURIComponent(name), 'x-mime': encodeURIComponent(mime ?? '') },
    });
    return { status: 'ok', data };
  } catch (e) {
    if (e instanceof Error) throw e;
    return { status: 'error', error: e as AppError };
  }
}

type Hook = (name: string, mime: string | null, bytes: Uint8Array) => Promise<Result>;
let hook: Hook | null = null;

/** The browser mock answers in memory (mockIPC drops headers, so it cannot read the name). */
export function setImportBytesHook(next: Hook | null): void {
  hook = next;
}
