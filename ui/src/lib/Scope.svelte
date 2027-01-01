<script lang="ts">
  /**
   * Asks how much of a Mac may be read: everything, or chosen pieces of the home folder.
   * Pieces that are not chosen are not scanned, so macOS does not ask about them.
   */
  import AccessGuide from './AccessGuide.svelte';
  import FileIcon from './FileIcon.svelte';
  import { api, type Access, type Target } from './api';
  import { pieceName, t, tj } from './i18n';
  import { rise } from './motion';
  import { attempt, scan } from './state.svelte';

  let { access, target, step = 'ask', onclose }: { access: Access; target: Target; step?: 'ask' | 'pieces' | 'guide'; onclose: () => void } = $props();
  // svelte-ignore state_referenced_locally (only the first value counts)
  let page = $state(step);
  /** System Settings is open and the permission has not arrived yet. */
  let waits = $state(false);
  // svelte-ignore state_referenced_locally
  let chosen = $state<string[]>(access.only ?? ['Desktop', 'Documents', 'Downloads'].filter((p) => access.pieces.includes(p)));

  async function start(only: string[] | null, where: Target) {
    // A repeated scan keeps the choice of folders.
    if (where.type !== 'again' && !(await attempt(api.setPieces(only).then(() => true)))) return;
    onclose();
    scan(where);
  }
  async function everything() {
    // Saved first, because macOS may restart the app once the permission is given.
    waits = !!(await attempt((target.type === 'again' ? Promise.resolve() : api.setPieces(null)).then(() => api.openPrivacySettings('disk')).then(() => true)));
  }
  $effect(() => {
    if (!waits) return;
    const timer = setInterval(async () => {
      if ((await api.access().catch(() => null))?.full) start(null, target);
    }, 1500);
    return () => clearInterval(timer);
  });
  const flip = (p: string) => { chosen = chosen.includes(p) ? chosen.filter((x) => x !== p) : [...chosen, p]; };
</script>

{#key page}
  <div class={['scope', { wide: page === 'guide' }]} in:rise>
    {#if page === 'ask'}
      <h1>{tj('ask_where', 'ask_where_plain')}</h1>
      <p class="muted">{t('ask_where_sub')}</p>
      <ul class="group">
        <li>
          <button onclick={() => (page = 'guide')}><FileIcon kind="disk" /><span class="grow"><b>{t('ask_all')}</b><small>{t('ask_all_sub')}</small></span></button>
        </li>
        <li><button onclick={() => (page = 'pieces')}><FileIcon kind="folder" /><span class="grow"><b>{t('ask_some')}</b><small>{t('ask_some_sub')}</small></span></button></li>
      </ul>
      <div class="acts">
        <button class="btn quiet" onclick={onclose}>{t('cancel')}</button>
        <button class="btn quiet" onclick={() => start(null, target)}>{t('ask_none')}</button>
      </div>
    {:else if page === 'guide'}
      <AccessGuide {waits} onopen={everything} />
      <div class="acts"><button class="btn quiet" onclick={() => { waits = false; if (step === 'ask') page = 'ask'; else onclose(); }}>{t('m_back')}</button></div>
    {:else}
      <h1>{t('pieces')}</h1>
      <p class="muted">{t('pieces_sub')}</p>
      <ul class="group">
        {#each access.pieces as p (p)}
          <li><label><input type="checkbox" checked={chosen.includes(p)} onchange={() => flip(p)} /><span class="grow">{pieceName(p)}</span></label></li>
        {/each}
      </ul>
      <div class="acts">
        <button class="btn quiet" onclick={() => (step === 'ask' ? (page = 'ask') : onclose())}>{t('m_back')}</button>
        <button class="btn main" disabled={!chosen.length} onclick={() => start(chosen.length === access.pieces.length ? null : chosen, { type: 'home' })}>{t('pieces_go')}</button>
      </div>
    {/if}
  </div>
{/key}

<style>
  .scope { width: min(420px, 100%); display: flex; flex-direction: column; align-items: center; text-align: center; }
  .wide { width: 100%; }
  h1 { font-size: var(--question); font-weight: 400; letter-spacing: -0.025em; }
  h1 + p { margin: 8px 0 22px; text-wrap: balance; }
  ul { width: 100%; }
  li:not(:last-child) { box-shadow: inset 0 -1px 0 var(--line); }
  li button, label { width: 100%; display: flex; align-items: center; gap: 12px; border: 0; background: none; text-align: left; padding: 10px 16px 10px 12px; transition: background 0.15s; }
  li button { padding-block: 12px; }
  li button:hover, label:hover { background: var(--hover); }
  small { display: block; font-size: var(--small); color: var(--muted); }
  .acts { display: flex; gap: 10px; margin-top: 18px; }
</style>
