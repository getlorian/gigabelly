<script lang="ts">
  import { bytes, count, shortPath } from './format';
  import { t } from './i18n';
  import { expand } from './motion';
  import type { Overview } from './api';

  /** `onwhole` scans the whole disk. */
  let { o, onwhole }: { o: Overview; onwhole: () => void } = $props();
  const uid = $props.id();
  let open = $state(false);
  const b = $derived(o.balance);
  // After a cleanup the list is smaller but the disk is not, until the trash is emptied.
  const shown = $derived(!!b && b.found === o.size && Math.abs(b.found - b.used) > 1e9);
  const home = $derived(!o.whole_disk && shortPath(o.root) === '~');
  const unseen = $derived(home ? t('gap_unseen_home') : [t('gap_unseen_sub'), o.denied ? t('gap_denied', { n: count(o.denied) }) : '', o.skipped ? t('gap_skipped') : ''].filter(Boolean).join(' '));
</script>

{#snippet row(sign: string, name: string, size: number, sub: string)}
  <li>
    <div class="grow"><b>{name}</b>{#if sub}<p class="muted">{sub}</p>{/if}</div>
    <span class="num">{sign}{bytes(size)}</span>
  </li>
{/snippet}

{#if b && shown}
  <div class="gap" transition:expand>
    <button class="ask" aria-expanded={open} aria-controls={uid} onclick={() => (open = !open)}>{t('gap_ask', { a: bytes(b.used) })}</button>
    {#if open}
      <div id={uid} transition:expand>
        <ul class="group">
          {@render row('', t('gap_found'), b.found, '')}
          {#if b.shared > 5e7}{@render row('− ', t('gap_shared'), b.shared, t('gap_shared_sub'))}{/if}
          {#if b.unseen > 5e7}{@render row('+ ', t(home ? 'gap_outside' : 'gap_unseen'), b.unseen, unseen)}{/if}
          {#if b.spare > 5e7}{@render row('− ', t('gap_spare'), b.spare, t('gap_spare_sub'))}{/if}
          {@render row('= ', t('gap_used'), b.used, '')}
        </ul>
        {#if home}<button class="btn" onclick={onwhole}>{t('gap_whole')}</button>{/if}
      </div>
    {/if}
  </div>
{/if}

<style>
  .gap { width: 100%; text-align: center; }
  .ask { border: 0; background: none; padding: 6px 0 0; color: var(--accent-text); font-size: var(--small); }
  .ask:hover { text-decoration: underline; }
  ul { margin: 14px 0; text-align: left; }
  li { display: flex; align-items: baseline; gap: 20px; padding: 10px 16px; }
  li:not(:last-child) { box-shadow: inset 0 -1px 0 var(--line); }
  li b { font-weight: 500; }
  li p { font-size: var(--note); max-width: 52ch; }
  li .num { white-space: nowrap; }
</style>
