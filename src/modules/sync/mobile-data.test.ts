import { describe, expect, it } from 'vitest';
import { mobileDataBanner } from './mobile-data';

describe('the "Allow over mobile data" banner', () => {
  it('is not there before the device is known, or while Sync is not paused on mobile data', () => {
    expect(mobileDataBanner(undefined)).toBeNull();
    expect(mobileDataBanner({ paused_on_mobile_data: false })).toBeNull();
  });

  it('says Sync is paused, what Allow does and offers the button', () => {
    expect(mobileDataBanner({ paused_on_mobile_data: true })).toEqual({
      title: 'Sync is paused on mobile data.',
      body: 'Allow it to keep your devices in step over Tailscale. Sessions are small.',
      button: 'Allow',
    });
  });
});
