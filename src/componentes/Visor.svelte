<script>
  // Scroll continuo. Solo existen en el DOM las páginas cerca de la pantalla:
  // las posiciones se calculan con las medidas que da Rust al abrir, así que un
  // PDF de 3000 páginas cuesta lo mismo que uno de 3.
  import Pagina from "./Pagina.svelte";
  import { doc, vista, ponerZoom, ZOOM_MIN, ZOOM_MAX } from "../lib/pdf.svelte.js";
  import { ajustes } from "../lib/ajustes.svelte.js";

  const HUECO = 14;
  const MARGEN = 28;
  const PT = 96 / 72; // px de CSS por punto al 100 %

  let caja = $state();
  let ancho = $state(0);
  let alto = $state(0);
  let arriba = $state(0);
  let dpr = $state(window.devicePixelRatio || 1);

  const paginas = $derived(doc.actual?.paginas ?? []);
  const esc = $derived(vista.zoom * PT);
  const maxW = $derived(paginas.reduce((m, p) => Math.max(m, p.w), 1));

  // Arriba de cada página, en px de CSS.
  const tops = $derived.by(() => {
    const t = new Array(paginas.length);
    let y = MARGEN;
    for (let i = 0; i < paginas.length; i++) {
      t[i] = y;
      y += paginas[i].h * esc + HUECO;
    }
    return t;
  });
  const total = $derived(paginas.length ? tops[paginas.length - 1] + paginas[paginas.length - 1].h * esc + MARGEN : 0);
  const anchoTotal = $derived(Math.max(ancho, maxW * esc + MARGEN * 2));

  // Primera página cuyo final pasa de `y`.
  function buscar(y) {
    let lo = 0, hi = paginas.length - 1;
    while (lo < hi) {
      const m = (lo + hi) >> 1;
      if (tops[m] + paginas[m].h * esc < y) lo = m + 1;
      else hi = m;
    }
    return lo;
  }

  const rango = $derived.by(() => {
    if (!paginas.length) return [0, -1];
    return [Math.max(0, buscar(arriba - alto) ), Math.min(paginas.length - 1, buscar(arriba + alto * 2))];
  });

  // Escala de las imágenes de alta: se espera a que el zoom se quede quieto.
  let escalaImg = $state(1);
  let espera;
  $effect(() => {
    const objetivo = esc * dpr;
    clearTimeout(espera);
    espera = setTimeout(() => (escalaImg = objetivo), escalaImg ? 140 : 0);
    return () => clearTimeout(espera);
  });
  // Tope de píxeles por página (las teselas para zoom muy grande llegan después).
  const tope = (p) => Math.min(escalaImg, Math.sqrt(30e6 / (p.w * p.h)));

  // Ajustes automáticos de zoom.
  $effect(() => {
    if (!paginas.length || !ancho) return;
    if (vista.ajuste === "ancho") vista.zoom = clampZ((ancho - MARGEN * 2 - 12) / (maxW * PT));
    else if (vista.ajuste === "pagina") {
      const p = paginas[vista.pagina] ?? paginas[0];
      vista.zoom = clampZ(Math.min((ancho - MARGEN * 2) / (p.w * PT), (alto - MARGEN * 2) / (p.h * PT)));
    }
  });
  const clampZ = (z) => Math.max(ZOOM_MIN, Math.min(ZOOM_MAX, z));

  // Página actual: la que cruza el centro de la pantalla.
  $effect(() => {
    if (paginas.length) vista.pagina = buscar(arriba + alto / 2);
  });

  // Saltos pedidos desde fuera (miniaturas, teclado, campo de página).
  $effect(() => {
    const salto = vista.irA;
    if (!salto || !caja) return;
    vista.irA = null;
    caja.scrollTop = tops[salto.pagina] - (vista.ajuste === "pagina" ? MARGEN : 12);
  });

  // Al cambiar de documento, arriba del todo.
  $effect(() => {
    doc.actual?.id;
    if (caja) caja.scrollTop = 0;
  });

  // Zoom con Ctrl + rueda, fijo en el punto del ratón.
  function rueda(e) {
    if (!e.ctrlKey) return;
    e.preventDefault();
    const r = caja.getBoundingClientRect();
    const my = e.clientY - r.top, mx = e.clientX - r.left;
    const yDoc = caja.scrollTop + my;
    const i = buscar(yDoc);
    const frac = (yDoc - tops[i]) / (paginas[i].h * esc);
    const fx = (caja.scrollLeft + mx) / anchoTotal;
    ponerZoom(vista.zoom * Math.exp(-e.deltaY * 0.0022));
    // Después de que Svelte recalcule las posiciones:
    queueMicrotask(() => requestAnimationFrame(() => {
      caja.scrollTop = tops[i] + frac * paginas[i].h * esc - my;
      caja.scrollLeft = fx * anchoTotal - mx;
    }));
  }

  $effect(() => {
    const m = matchMedia(`(resolution: ${dpr}dppx)`);
    const cambio = () => (dpr = window.devicePixelRatio || 1);
    m.addEventListener("change", cambio);
    return () => m.removeEventListener("change", cambio);
  });
</script>

<div
  class="visor mesa"
  data-fondo={ajustes.fondo}
  bind:this={caja}
  bind:clientWidth={ancho}
  bind:clientHeight={alto}
  onscroll={() => (arriba = caja.scrollTop)}
  onwheel={rueda}
  tabindex="-1"
>
  <div class="lienzo" style="height:{total}px; width:{anchoTotal}px">
    {#each { length: rango[1] - rango[0] + 1 } as _, k (doc.actual.id + ":" + (rango[0] + k))}
      {@const i = rango[0] + k}
      {@const p = paginas[i]}
      <Pagina
        id={doc.actual.id}
        {i}
        pt={p}
        w={p.w * esc}
        h={p.h * esc}
        x={(anchoTotal - p.w * esc) / 2}
        y={tops[i]}
        escala={tope(p)}
      />
    {/each}
  </div>
</div>

<style>
  .visor { position: relative; flex: 1; min-width: 0; overflow: auto; outline: none; }
  .lienzo { position: relative; }
</style>
