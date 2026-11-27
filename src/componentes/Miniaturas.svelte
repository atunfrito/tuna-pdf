<script>
  // Panel lateral con las miniaturas. Igual que el visor: solo se crean las que
  // se ven, y la actual se mantiene a la vista.
  import { doc, vista, irA, urlPagina } from "../lib/pdf.svelte.js";

  const ANCHO = 118;
  const PIE = 22;
  const HUECO = 12;
  const ARRIBA = 14;

  let caja = $state();
  let alto = $state(0);
  let arriba = $state(0);
  const dpr = window.devicePixelRatio || 1;

  const paginas = $derived(doc.actual?.paginas ?? []);
  const altos = $derived(paginas.map((p) => Math.round((p.h / p.w) * ANCHO)));
  const tops = $derived.by(() => {
    const t = [];
    let y = ARRIBA;
    for (const a of altos) {
      t.push(y);
      y += a + PIE + HUECO;
    }
    return t;
  });
  const total = $derived(paginas.length ? tops.at(-1) + altos.at(-1) + PIE + ARRIBA : 0);

  function buscar(y) {
    let lo = 0, hi = paginas.length - 1;
    while (lo < hi) {
      const m = (lo + hi) >> 1;
      if (tops[m] + altos[m] + PIE < y) lo = m + 1;
      else hi = m;
    }
    return lo;
  }
  const rango = $derived(paginas.length ? [buscar(arriba - 200), buscar(arriba + alto + 200)] : [0, -1]);

  // Que la actual no se salga del panel.
  $effect(() => {
    const i = vista.pagina;
    if (!caja || !paginas.length) return;
    const y = tops[i], fin = y + altos[i] + PIE;
    if (y < caja.scrollTop + 8) caja.scrollTo({ top: y - 8 });
    else if (fin > caja.scrollTop + alto - 8) caja.scrollTo({ top: fin - alto + 8 });
  });
</script>

<div class="mins" bind:this={caja} bind:clientHeight={alto} onscroll={() => (arriba = caja.scrollTop)}>
  <div style="height:{total}px; position:relative">
    {#each { length: rango[1] - rango[0] + 1 } as _, k (doc.actual.id + ":" + (rango[0] + k))}
      {@const i = rango[0] + k}
      <button
        type="button"
        class="min"
        class:actual={i === vista.pagina}
        style="top:{tops[i]}px"
        onclick={() => irA(i)}
        aria-label="Página {paginas[i].label}"
      >
        <span class="img" style="height:{altos[i]}px">
          <img src={urlPagina(doc.actual.id, i, (ANCHO * dpr) / paginas[i].w)} alt="" loading="lazy" draggable="false" />
        </span>
        <span class="num">{paginas[i].label}</span>
      </button>
    {/each}
  </div>
</div>

<style>
  .mins { height: 100%; overflow-y: auto; overflow-x: hidden; }
  .min {
    position: absolute; left: 50%; translate: -50% 0; width: 136px; padding: 0; border: 0; background: none;
    display: flex; flex-direction: column; align-items: center; gap: 6px;
  }
  .img {
    width: 118px; background: #fff; border-radius: 3px; overflow: hidden; display: block;
    box-shadow: 0 0 0 1px var(--line2), var(--pastilla); transition: box-shadow .15s;
  }
  img { width: 100%; height: 100%; display: block; }
  .num { font-size: var(--fs-meta); color: var(--ink3); line-height: 16px; padding: 0 7px; border-radius: 8px; }
  .min:hover .img { box-shadow: 0 0 0 1px var(--ink3), var(--pastilla); }
  .actual .img { box-shadow: 0 0 0 2px var(--red), var(--pastilla); }
  .actual .num { background: var(--red); color: #fff; font-weight: 600; }
</style>
