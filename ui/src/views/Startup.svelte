<script lang="ts">
  import AppIcon from '../lib/AppIcon.svelte';
  import Dots from '../lib/Dots.svelte';
  import Page from '../lib/Page.svelte';
  import { api, type Starter } from '../lib/api';
  import { t, tj } from '../lib/i18n';
  import { rise } from '../lib/motion';
  import { ledge } from '../lib/season.svelte';
  import { attempt, onMac } from '../lib/state.svelte';

  let list = $state.raw<Starter[] | null>(null);
  const load = () => attempt(api.startupList()).then((r) => (list = r ?? list ?? []));
  $effect(() => { load(); });
</script>

<!-- The user may come back from the system settings. -->
<svelte:window onfocus={load} />
<Page view="startup">
  {#snippet tools()}<button class="btn" onclick={() => attempt(api.openStartupSettings())}>{t('su_settings')}</button>{/snippet}
  <div class="scroll">
    {#if !list}<Dots />
    {:else if list.length}
      <div in:rise>
        <p class="lead">{t(list.length === 1 ? 'su_one' : 'su_count', { n: list.length })}</p>
        <p class="muted how">{t('su_how')}</p>
        <ul class="group" {@attach ledge}>
          {#each list as s (s.name)}
            <li><AppIcon path={s.icon ?? undefined} name={s.name} /><span class="grow"><b class="cut">{s.name}</b><small class="muted">{t(s.background ? 'su_background' : 'su_opens')}</small></span></li>
          {/each}
        </ul>
      </div>
    {:else}<p class="muted" in:rise>{tj('su_none', 'su_none_plain')}</p>{/if}
    {#if list}<p class="muted foot">{t(onMac() ? 'su_more' : 'su_more_win')}</p>{/if}
  </div>
</Page>

<style>
  .lead { font-size: var(--lead); }
  .how { margin: 4px 0 18px; }
  li { --icon: 42px; display: flex; align-items: center; gap: 12px; padding: 8px 16px 8px 12px; }
  li:not(:last-child) { box-shadow: inset 0 -1px 0 var(--line); }
  b { display: block; font-weight: 500; }
  small { display: block; font-size: var(--small); }
  .foot { margin-top: 14px; font-size: var(--small); }
</style>
