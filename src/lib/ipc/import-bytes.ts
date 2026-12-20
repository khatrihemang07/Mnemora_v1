import { invoke } from '@tauri-apps/api/core';
import { detectOs, type Os } from '../platform';
import { type AppError, commands, type StagedFile } from './bindings';

type Result = { status: 'ok'; data: StagedFile } | { status: 'error'; error: AppError };

/**
 * `attachment_import_bytes` is the one command with no generated binding: its bytes are the raw
 * IPC body (a JSON number array would make a 25 MB paste about 100 MB of JSON), which
 * tauri-specta cannot type. This is its typed wrapper. Name and clipboard type ride in the
 * `x-name` and `x-mime` headers, percent-encoded because a header value cannot hold any text.
 * On Android it falls back to `attachment_import_base64`. Use it as `unwrap(attachmentImportBytes(...))`, like a generated command.
 */
export async function attachmentImportBytes(
  name: string,
  mime: string | null,
  bytes: Uint8Array,
  os: Os = detectOs(),
): Promise<Result> {
  if (hook) return hook(name, mime, bytes);
  if (!carriesRawBody(os)) return commands.attachmentImportBase64(name, mime, toBase64(bytes));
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

/**
 * Android's IPC does not deliver a raw request body to Rust, so there the bytes go as a base64
 * argument (`attachment_import_base64`). This is the one place the platform decides.
 */
export const carriesRawBody = (os: Os): boolean => os !== 'android';

/** Base64 of `bytes`, in slices so a 25 MB paste does not overflow `String.fromCharCode`. */
export function toBase64(bytes: Uint8Array): string {
  let bin = '';
  for (let at = 0; at < bytes.length; at += 0x8000) {
    bin += String.fromCharCode(...bytes.subarray(at, at + 0x8000));
  }
  return btoa(bin);
}

type Hook = (name: string, mime: string | null, bytes: Uint8Array) => Promise<Result>;
let hook: Hook | null = null;

/** The browser mock answers in memory (mockIPC drops headers, so it cannot read the name). */
export function setImportBytesHook(next: Hook | null): void {
  hook = next;
}
