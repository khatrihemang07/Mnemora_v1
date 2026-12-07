<!--
  RouterRoot: mounts sv-router's `<Router />` once, for the app's lifetime. Its routes are stubs
  that draw nothing; it exists to run navigation, history and `beforeLoad`, which fills the page
  cache. The pages themselves are drawn by `PageView`.
-->
<script lang="ts">
  import { Router } from 'sv-router';
</script>

<Router />
