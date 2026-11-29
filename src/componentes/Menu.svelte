<script>
  // Menú flotante de tuna-fonts (su MenuContextual): el mismo para el menú «más»,
  // el de formas, el de impresoras y el del clic derecho. No se sale de la
  // ventana, se cierra con Esc, al hacer clic fuera o si la ventana pierde el foco.
  //
  // opciones: [{ texto, icono?, atajo?, marcada?, separador?, titulo?, peligro?, accion }]
  // (una entrada con solo `titulo` es un rótulo de sección).
  import { Check } from "@lucide/svelte";

  let { x, y, opciones, oncerrar, ancho = null } = $props();

  let caja = $state();
  let pos = $state({ left: x, top: y });
  $effect(() => {
    if (!caja) return;
    const r = caja.getBoundingClientRect();
    pos = { left: Math.max(8, Math.min(x, innerWidth - r.width - 8)), top: Math.max(8, Math.min(y, innerHeight - r.height - 8)) };
  });

  function elegir(o) {
    oncerrar();
    o.accion?.();
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && oncerrar()} onblur={oncerrar} />
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="fondo" onclick={oncerrar} oncontextmenu={(e) => (e.preventDefault(), oncerrar())}></div>
<div class="menu" bind:this={caja} style:left="{pos.left}px" style:top="{pos.top}px" style:min-width={ancho ? `${ancho}px` : null} role="menu">
  {#each opciones as o, i (i)}
    {#if o.separador}<span class="sep"></span>{/if}
    {#if o.titulo}
      <span class="tit">{o.titulo}</span>
    {:else}
      <button type="button" class="op" class:peligro={o.peligro} role="menuitem" disabled={o.desactivada} onclick={() => elegir(o)}>
        {#if o.icono}<o.icono size={14} strokeWidth={1.9} />{/if}
        <span class="txt">{o.texto}</span>
        {#if o.marcada}<Check size={13} strokeWidth={2.2} />{:else if o.atajo}<kbd>{o.atajo}</kbd>{/if}
      </button>
    {/if}
  {/each}
</div>

<style>
  .fondo { position: fixed; inset: 0; z-index: 60; }
  .menu {
    position: fixed;
    z-index: 61;
    min-width: 210px;
    max-width: 300px;
    max-height: calc(100vh - 16px);
    overflow-y: auto;
    scrollbar-width: none;
    display: flex;
    flex-direction: column;
    padding: 5px;
    border-radius: 12px;
    background: var(--win);
    color: var(--ink);
    box-shadow: 0 12px 30px rgba(0, 0, 0, 0.18), 0 0 0 1px var(--line2);
    animation: tf-up 0.12s ease-out;
  }
  .tit { padding: 6px 10px 4px; font: 600 var(--fs-meta) var(--sans); letter-spacing: 0.08em; text-transform: uppercase; color: var(--ink3); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .sep { height: 1px; margin: 4px 6px; background: var(--line2); flex: none; }
  .op { flex: none; height: 30px; padding: 0 10px; border: 0; border-radius: 7px; background: transparent; color: var(--ink); font: 500 var(--fs-small) var(--sans); display: flex; align-items: center; gap: 9px; text-align: left; transition: background-color 0.12s; }
  .op:hover:not(:disabled) { background: var(--hov); }
  .op:disabled { opacity: 0.4; cursor: default; }
  .op .txt { flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .op.peligro { color: var(--red); }
  kbd { font: 500 var(--fs-meta) var(--mono); color: var(--ink3); }
</style>
