/**
 * Dev-only sample Attachments (see mock-attachments.ts), on items the Activity sample already
 * made, so they are on screen without any query flag:
 *  - Task "Pay rent" (`i-rent`): one Comment with two pictures and a PDF (open it from the Task
 *    sheet's Comments);
 *  - Journal Entry `e-wed2` (today's, "Quiet start: dinner with Ravi…"): a picture, and a second
 *    picture whose file has not arrived (cloud badge; tap says when it arrives);
 *  - Task "Plan weekend hike" (`i-hike`): a trail picture and a PDF on its notes (its notes are
 *    seeded here so the card shows).
 */
import type { createAttachmentsMock } from './mock-attachments';
import { seedPicture } from './mock-attachments';

type Mock = ReturnType<typeof createAttachmentsMock>;

export function seedAttachments(
  att: Mock,
  todo: { handle: (cmd: string, a: Record<string, unknown>) => unknown },
): void {
  const meter = att.seedFile(
    'meter',
    'meter-reading.jpg',
    'image/jpeg',
    412_000,
    seedPicture('Meter 4821', 200),
  );
  const kitchen = att.seedFile(
    'kitchen',
    'kitchen-damp.png',
    'image/png',
    1_240_000,
    seedPicture('Kitchen wall', 20),
  );
  const lease = att.seedFile(
    'lease',
    'Lease-signed.pdf',
    'application/pdf',
    284_000,
    'data:text/plain,Mock%20PDF',
  );
  const comment = todo.handle('todo_comment_add', {
    taskId: 'i-rent',
    body: 'Landlord sent the signed lease, and I took two photos for the deposit dispute.',
  }) as { id: string };
  att.attach('comment', comment.id, [meter, kitchen, lease]);

  const dinner = att.seedFile(
    'dinner',
    'dinner-with-ravi.jpg',
    'image/jpeg',
    905_000,
    seedPicture('Dinner', 330),
  );
  const menu = att.seedFile(
    'menu',
    'menu-from-phone.jpg',
    'image/jpeg',
    2_100_000,
    seedPicture('Menu', 140),
    false,
  );
  att.attach('entry', 'e-wed2', [dinner, menu]);

  const trail = att.seedFile(
    'trail',
    'trail-map.png',
    'image/png',
    330_000,
    seedPicture('Trail map', 110),
  );
  const permit = att.seedFile(
    'permit',
    'park-permit.pdf',
    'application/pdf',
    96_000,
    'data:text/plain,Mock%20PDF',
  );
  todo.handle('todo_task_update', {
    id: 'i-hike',
    title: 'Plan weekend hike',
    notes: 'Start early. Bring water and the permit.\n\n- [ ] Print the trail map',
    sessionId: 'seed',
  });
  att.attach('task_notes', 'i-hike', [trail, permit]);
}
