<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import ItemRow from '../lib/ItemRow.svelte';
  import KindPicker from '../lib/KindPicker.svelte';
  import Page from '../lib/Page.svelte';
  import SelectionBar from '../lib/SelectionBar.svelte';
  import { api, type Item, type Kind } from '../lib/api';
  import { tj } from '../lib/i18n';
  import { rise } from '../lib/motion';
  import { ledge } from '../lib/season.svelte';
  import { app, attempt, selection } from '../lib/state.svelte';

  let kind = $state<Kind | ''>(app.boysKind);
  app.boysKind = '';
  let list = $state.raw<{ kind: Kind | ''; items: Item[] } | null>(null);
  $effect(() => {
    void app.rev;
    const k = kind;
    if (app.overview) attempt(api.bigBoys(k || null)).then((r) => { if (k === kind) list = { kind: k, items: r ?? [] }; });
  });

  // Picking a file at least half the size of the largest one makes Belly react to its weight.
  let picked = 0;
  $effect(() => {
    const biggest = list?.items[0]?.size ?? Infinity;
    const sizes = [...selection.values()];
    const more = sizes.length > picked;
    picked = sizes.length;
    if (!more || sizes.at(-1)! < biggest / 2 || untrack(() => app.heavy)) return;
    app.heavy = true;
    timer = setTimeout(() => (app.heavy = false), 6500);
  });
  let timer: ReturnType<typeof setTimeout>;
  onDestroy(() => {
    clearTimeout(timer);
    app.heavy = false;
  });
</script>

<Page view="boys" scan>
  {#snippet tools()}<KindPicker bind:value={kind} />{/snippet}
  <div class="scroll">
    {#if list}
      {#key list.kind}
        <div in:rise>
          {#if list.items.length}<ul class="group" {@attach ledge}>{#each list.items as i (i.id)}<ItemRow item={i} />{/each}</ul>
          {:else}<p class="muted">{tj('empty_list', 'empty_plain')}</p>{/if}
        </div>
      {/key}
    {/if}
  </div>
  <SelectionBar />
</Page>
