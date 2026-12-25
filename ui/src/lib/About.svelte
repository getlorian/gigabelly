<script lang="ts">
  /** Sheet that says what a file or folder is and what happens if it is removed. */
  import FileIcon from './FileIcon.svelte';
  import Modal from './Modal.svelte';
  import { around, lookup } from './about';
  import type { Item } from './api';
  import { bytes, pathOf, shortPath } from './format';
  import { aboutText, refusal, t, tj } from './i18n';
  import { appNames, ownerName } from './owner.svelte';
  import { app } from './state.svelte';

  // Kept while the sheet closes.
  let item = $state.raw<Item | null>(null);
  $effect.pre(() => {
    if (app.about) item = app.about;
  });
  const path = $derived(item ? pathOf(item) : '');
  const known = $derived(lookup(path));
  const near = $derived(known ? null : around(path));
  const text = $derived(known ? aboutText(known) : null);
  const outer = $derived(near && aboutText(near.known));
  const owner = $derived(item?.dir ? ownerName(item, appNames()) : '');
  const close = () => (app.about = null);
</script>

<Modal open={!!app.about} label={t('about')} onclose={close}>
  {#if item}
    <div class="top">
      <FileIcon kind={item.kind} />
      <div class="grow">
        <h1 class="cut" title={item.name}>{item.name}</h1>
        <p class="path">{shortPath(item.place)} · {bytes(item.size)}</p>
      </div>
    </div>
    <div class="text">
      {#if owner && owner !== item.name}<p><b>{t('about_owner')}</b>{owner}</p>{/if}
      {#if text}
        <p><b>{t('about')}</b>{text.what}</p>
        <p><b>{t('if_removed')}</b>{text.after}</p>
      {:else}
        <p>{tj('about_unknown', 'about_unknown_plain')}</p>
        {#if near && outer}<p><b>{t('about_inside', { a: shortPath(near.path) })}</b>{outer.what}</p>{/if}
      {/if}
      {#if item.locked}<p class="muted">{t('about_locked', { a: refusal(item.locked) })}</p>{/if}
    </div>
    <div class="end"><button class="btn main" onclick={close}>{t('about_ok')}</button></div>
  {/if}
</Modal>

<style>
  .top { display: flex; align-items: center; gap: 14px; }
  .top > :global(svg) { width: 40px; height: 40px; flex: none; }
  .grow { min-width: 0; }
  h1 { font-size: var(--lead); margin: 0; }
  .path { margin: 2px 0 0; overflow-wrap: anywhere; }
  .text { display: grid; gap: 14px; margin-top: 20px; user-select: text; -webkit-user-select: text; }
  .text p { margin: 0; overflow-wrap: anywhere; }
  b { display: block; font-size: var(--note); font-weight: 600; }
  .end { display: flex; justify-content: flex-end; padding-top: 22px; }
</style>
