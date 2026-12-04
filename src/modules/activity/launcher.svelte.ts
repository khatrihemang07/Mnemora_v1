/** A search asked for from outside Activity (the `/` key); the page takes it once it is showing. */
class ActivityLauncher {
  search = $state(false);
}
export const activityLauncher = new ActivityLauncher();

/** Opens Activity's search view (or focuses it when it is already open). */
export const requestActivitySearch = () => {
  activityLauncher.search = true;
};
