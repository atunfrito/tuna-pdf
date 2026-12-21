<script>
  // Panel izquierdo (el «All tools» de PdfCraft): las herramientas del modo
  // elegido arriba (todas, leer, editar, convertir, firmar), una por fila.
  import { X } from "@lucide/svelte";
  import { t } from "../lib/i18n.svelte.js";

  let { titulo, herramientas, activa = null, oncerrar } = $props();
</script>

<aside class="herramientas">
  <div class="cab">
    {#key titulo}<h2 class="titulo-anim">{titulo}</h2>{/key}
    <button type="button" class="cerrar" title={t("Cerrar")} aria-label={t("Cerrar")} onclick={oncerrar}><X size={13} strokeWidth={2} /></button>
  </div>
  {#key titulo}
  <div class="lista cascada">
    {#each herramientas as h, i (h.id ?? i)}
      {#if h.seccion}
        <span class="etiqueta seccion" style:animation-delay="{i * 18}ms">{h.seccion}</span>
      {:else}
        <button type="button" class="herr" class:activa={activa === h.id} onclick={h.hacer} disabled={h.desactivada} style:animation-delay="{i * 18}ms">
          <h.icono size={17} strokeWidth={1.75} />
          <span class="txt">{h.nombre}</span>
          {#if h.atajo}<kbd>{h.atajo}</kbd>{/if}
        </button>
      {/if}
    {/each}
  </div>
  {/key}
</aside>

<style>
  .herramientas { width: 250px; flex: none; display: flex; flex-direction: column; min-height: 0; background: var(--side); border-right: 1px solid var(--line); }
  .cab { display: flex; align-items: center; justify-content: space-between; padding: 14px 12px 8px 18px; }
  .titulo-anim { animation: tf-fade .2s ease-out; }
  h2 { margin: 0; font-size: var(--fs-lead); font-weight: 700; letter-spacing: -0.01em; }
  .lista { flex: 1; overflow-y: auto; padding: 0 8px 16px; display: flex; flex-direction: column; gap: 1px; }
  .seccion { padding: 14px 10px 6px; }
  .herr {
    display: flex; align-items: center; gap: 12px; height: 36px; padding: 0 10px; border: 0; border-radius: 8px; background: transparent;
    color: var(--ink2); font: 500 var(--fs-body) var(--sans); text-align: left; transition: background-color .15s, color .15s;
  }
  .herr :global(svg) { color: var(--ink2); flex: none; }
  .herr:hover:not(:disabled) { background: var(--hov); color: var(--ink); }
  .herr.activa { background: var(--chip); color: var(--ink); font-weight: 600; }
  .herr.activa :global(svg) { color: var(--ink); }
  .herr:disabled { opacity: .4; cursor: default; }
  .txt { flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  kbd { font: 500 var(--fs-meta) var(--mono); color: var(--ink3); }
</style>
