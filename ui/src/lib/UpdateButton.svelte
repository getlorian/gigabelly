<script lang="ts">
  import { percent } from './format';
  import { t } from './i18n';
  import { app, update } from './state.svelte';

  let { class: name }: { class: string } = $props();
  const text = $derived.by(() => {
    const step = app.updating;
    if (step === null) return t('up_go', { v: app.boot!.update! });
    if (step === 'wait') return t('up_wait');
    if (step === 'install') return t('up_install');
    return t('up_loading', { p: percent(step.download / 100) });
  });
</script>

<button class={[name, 'num']} disabled={app.updating !== null} aria-live="polite" onclick={update}>{text}</button>
