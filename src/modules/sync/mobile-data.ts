import { commands, type ThisDevice } from '../../lib/ipc/bindings';
import { unwrap } from '../../lib/ipc/unwrap';

/**
 * The phone is on mobile data and "Allow over mobile data" (Settings › Sync) is off, so nothing
 * listens or dials. Rust decides "paused" (`paused_on_mobile_data`); this file words it and acts on
 * the button.
 */

export interface MobileDataBannerText {
  title: string;
  body: string;
  button: string;
}

/** The banner on Devices, the Welcome card and the Pair sheet, or `null` while Sync is not paused on mobile data. */
export function mobileDataBanner(
  device: Pick<ThisDevice, 'paused_on_mobile_data'> | undefined,
): MobileDataBannerText | null {
  if (!device?.paused_on_mobile_data) return null;
  return {
    title: 'Sync is paused on mobile data.',
    body: 'Allow it to keep your devices in step over Tailscale. Sessions are small.',
    button: 'Allow',
  };
}

/** What the banner's button does: the same as switching "Allow over mobile data" on in Settings › Sync. */
export async function allowMobileData(): Promise<void> {
  await unwrap(commands.syncSetOption('mobile_data', true));
}
