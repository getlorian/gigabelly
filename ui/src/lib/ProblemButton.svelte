<script lang="ts">
  /** Copies the versions and the last error code, then opens the page for reporting a problem. */
  import { onMount } from 'svelte';
  import { api } from './api';
  import { t } from './i18n';
  import { attempt } from './state.svelte';
  import { lastCode } from './trouble';

  // Loaded early: WebKit allows writing to the clipboard only directly after a click.
  let versions = $state('');
  let copied = $state(false);
  onMount(() => {
    api.versions().then((v) => (versions = v), console.warn);
  });
  async function report() {
    const code = lastCode();
    await navigator.clipboard.writeText(versions + (code ? `\nError: ${code}` : '')).then(() => (copied = true), console.warn);
    await attempt(api.openIssues());
  }
</script>

<button class="btn" onclick={report}>{t(copied ? 'problem_copied' : 'problem')}</button>
