<script>
  // Un marcador del PDF y sus hijos (plegables).
  import { ChevronRight } from "@lucide/svelte";
  import Self from "./Marcador.svelte";
  import { irA } from "../lib/pdf.svelte.js";

  let { m, p, nivel = 0 } = $props();
  let abierto = $state(false);
  const actual = $derived(m.p === p.vista.pagina);
</script>

<div class="fila" class:actual style="padding-left:{4 + nivel * 12}px">
  {#if m.h.length}
    <button type="button" class="flecha" class:abierto onclick={() => (abierto = !abierto)} aria-label="+"><ChevronRight size={13} strokeWidth={2} /></button>
  {:else}
    <span class="flecha"></span>
  {/if}
  <button type="button" class="nombre" onclick={() => m.p != null && irA(m.p)} title={m.t}>{m.t}</button>
</div>
{#if abierto}
  {#each m.h as h}<Self m={h} {p} nivel={nivel + 1} />{/each}
{/if}

<style>
  .fila { display: flex; align-items: center; min-height: 28px; border-radius: 6px; transition: background-color .15s; }
  .fila:hover { background: var(--hov); }
  .fila.actual { background: var(--chip); }
  .fila.actual .nombre { font-weight: 600; color: var(--ink); }
  .flecha { width: 18px; height: 18px; flex: none; display: grid; place-items: center; border: 0; background: none; padding: 0; color: var(--ink3); }
  .flecha :global(svg) { transition: rotate .2s; }
  .flecha.abierto :global(svg) { rotate: 90deg; }
  .nombre { flex: 1; min-width: 0; text-align: left; border: 0; background: none; padding: 5px 6px 5px 2px; color: var(--ink2); font-size: var(--fs-small); line-height: 1.3; }
</style>
