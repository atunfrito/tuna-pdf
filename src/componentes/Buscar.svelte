<script>
  // Buscar en el documento (Ctrl F): flotante arriba a la derecha del visor.
  import { Search, ChevronUp, ChevronDown, X, CaseSensitive, WholeWord, LoaderCircle } from "@lucide/svelte";
  import { doc, buscar, irResultado } from "../lib/pdf.svelte.js";
  import { t } from "../lib/i18n.svelte.js";

  let { p } = $props();
  const b = $derived(p.busqueda);
  let campo = $state();
  let espera;

  $effect(() => {
    campo?.focus();
    campo?.select();
  });

  function escribir() {
    clearTimeout(espera);
    espera = setTimeout(() => buscar(p), 220);
  }
  function teclas(e) {
    if (e.key === "Enter") {
      e.preventDefault();
      if (b.resultados.length) irResultado(p, b.actual + (e.shiftKey ? -1 : 1));
      else buscar(p);
    }
    if (e.key === "Escape") cerrar();
  }
  function cerrar() {
    doc.buscar = false;
    b.resultados = [];
    b.actual = -1;
  }
  const alternar = (k) => ((b[k] = !b[k]), buscar(p));
</script>

<div class="buscar flotante">
  <span class="lupa">
    {#if b.buscando}<LoaderCircle size={15} strokeWidth={1.9} class="gira" />{:else}<Search size={15} strokeWidth={1.9} />{/if}
  </span>
  <input bind:this={campo} bind:value={b.q} oninput={escribir} onkeydown={teclas} placeholder={t("Buscar en el documento")} spellcheck="false" />
  {#if b.q.trim()}
    <span class="cuenta num" class:nada={!b.buscando && !b.resultados.length}>
      {#if b.resultados.length}{t("{a} de {b}", { a: b.actual + 1, b: b.resultados.length })}{:else if !b.buscando}{t("Sin resultados")}{/if}
    </span>
  {/if}
  <button type="button" class="ico" class:activo={b.mayus} title={t("Mayúsculas y minúsculas")} onclick={() => alternar("mayus")}><CaseSensitive size={16} strokeWidth={1.75} /></button>
  <button type="button" class="ico" class:activo={b.entera} title={t("Palabra entera")} onclick={() => alternar("entera")}><WholeWord size={16} strokeWidth={1.75} /></button>
  <span class="sep"></span>
  <button type="button" class="ico" title={t("Anterior (Shift Enter)")} disabled={!b.resultados.length} onclick={() => irResultado(p, b.actual - 1)}><ChevronUp size={16} strokeWidth={1.75} /></button>
  <button type="button" class="ico" title={t("Siguiente (Enter)")} disabled={!b.resultados.length} onclick={() => irResultado(p, b.actual + 1)}><ChevronDown size={16} strokeWidth={1.75} /></button>
  <button type="button" class="ico" title={t("Cerrar")} onclick={cerrar}><X size={15} strokeWidth={1.75} /></button>
</div>

<style>
  .buscar { position: absolute; top: 12px; right: 22px; z-index: 8; display: flex; align-items: center; gap: 2px; padding: 4px 4px 4px 10px; }
  .lupa { color: var(--ink3); display: flex; }
  input { width: 220px; height: 30px; border: 0; background: transparent; outline: none; padding: 0 8px; font-size: var(--fs-body); }
  .cuenta { font-size: var(--fs-meta); color: var(--ink3); padding: 0 6px; white-space: nowrap; }
  .cuenta.nada { color: var(--red); }
</style>
