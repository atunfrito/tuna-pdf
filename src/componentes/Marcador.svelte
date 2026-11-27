<script>
  // Un marcador del PDF y sus hijos (plegables). Doble clic para renombrar.
  import { ChevronRight, X } from "@lucide/svelte";
  import Self from "./Marcador.svelte";
  import { irA } from "../lib/pdf.svelte.js";
  import { t } from "../lib/i18n.svelte.js";

  let { m, p, nivel = 0, ruta = [], onrenombrar, onborrar } = $props();
  let abierto = $state(false);
  let editando = $state(false);
  const actual = $derived(m.p === p.vista.pagina);

  function terminar(e, guardar) {
    editando = false;
    const v = e.target.value.trim();
    if (guardar && v && v !== m.t) onrenombrar(ruta, v);
  }
</script>

<div class="fila" class:actual style="padding-left:{4 + nivel * 12}px">
  {#if m.h.length}
    <button type="button" class="flecha" class:abierto onclick={() => (abierto = !abierto)} aria-label="+"><ChevronRight size={13} strokeWidth={2} /></button>
  {:else}
    <span class="flecha"></span>
  {/if}
  {#if editando}
    <!-- svelte-ignore a11y_autofocus -->
    <input autofocus value={m.t} onblur={(e) => terminar(e, true)} onkeydown={(e) => (e.key === "Enter" && terminar(e, true), e.key === "Escape" && terminar(e, false))} />
  {:else}
    <button type="button" class="nombre" onclick={() => m.p != null && irA(m.p)} ondblclick={() => (editando = true)} title={m.t}>{m.t}</button>
    <button type="button" class="quitar" title={t("Borrar")} onclick={() => onborrar(ruta)}><X size={12} strokeWidth={2} /></button>
  {/if}
</div>
{#if abierto}
  {#each m.h as h, k}<Self m={h} {p} nivel={nivel + 1} ruta={[...ruta, k]} {onrenombrar} {onborrar} />{/each}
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
  .quitar { width: 20px; height: 20px; flex: none; margin-right: 4px; border: 0; border-radius: 999px; background: none; color: var(--ink3); display: grid; place-items: center; padding: 0; opacity: 0; }
  .fila:hover .quitar { opacity: 1; }
  .quitar:hover { background: var(--line2); color: var(--ink); }
  input { flex: 1; min-width: 0; height: 24px; margin-right: 4px; border: 1px solid var(--ink3); border-radius: 6px; background: var(--field); padding: 0 6px; font-size: var(--fs-small); outline: none; }
</style>
