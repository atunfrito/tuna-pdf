<script>
  // Presentación: pantalla completa, una página cada vez sobre negro.
  // Flechas, espacio, rueda o clic para pasar; Esc para salir.
  import { urlPagina } from "../lib/pdf.svelte.js";

  let { p, oncerrar } = $props();
  let i = $state(p.vista.pagina);
  let ancho = $state(window.innerWidth);
  let alto = $state(window.innerHeight);
  const dpr = window.devicePixelRatio || 1;
  const pg = $derived(p.paginas[i]);
  const k = $derived(Math.min(ancho / pg.w, alto / pg.h));

  $effect(() => {
    let f;
    import("@tauri-apps/api/window").then(({ getCurrentWindow }) => (f = getCurrentWindow()).setFullscreen(true)).catch(() => {});
    return () => f?.setFullscreen(false);
  });
  // Las dos siguientes, ya pedidas.
  $effect(() => {
    for (const j of [i + 1, i + 2]) if (p.paginas[j]) new Image().src = urlPagina(p, j, Math.min(ancho / p.paginas[j].w, alto / p.paginas[j].h) * dpr);
  });

  const ir = (d) => (i = Math.max(0, Math.min(p.paginas.length - 1, i + d)));
  function teclas(e) {
    e.preventDefault();
    if (e.key === "Escape") return salir();
    if (["ArrowRight", "ArrowDown", "PageDown", " ", "Enter"].includes(e.key)) ir(1);
    else if (["ArrowLeft", "ArrowUp", "PageUp", "Backspace"].includes(e.key)) ir(-1);
    else if (e.key === "Home") i = 0;
    else if (e.key === "End") i = p.paginas.length - 1;
  }
  function salir() {
    p.vista.irA = { pagina: i };
    oncerrar();
  }
  let ultimaRueda = 0;
  function rueda(e) {
    if (Date.now() - ultimaRueda < 250) return;
    ultimaRueda = Date.now();
    ir(e.deltaY > 0 ? 1 : -1);
  }
</script>

<svelte:window onkeydown={teclas} bind:innerWidth={ancho} bind:innerHeight={alto} />

<div class="presentacion" onclick={(e) => ir(e.clientX < ancho / 4 ? -1 : 1)} onwheel={rueda} role="presentation">
  {#key i}
    <img src={urlPagina(p, i, k * dpr)} alt="" style="width:{pg.w * k}px; height:{pg.h * k}px" draggable="false" />
  {/key}
  <span class="num cuenta">{i + 1} / {p.paginas.length}</span>
</div>

<style>
  .presentacion { position: fixed; inset: 0; z-index: 90; background: #000; display: grid; place-items: center; cursor: none; }
  .presentacion:hover { cursor: default; }
  img { display: block; background: #fff; animation: tf-fade .18s ease-out; }
  .cuenta { position: fixed; right: 18px; bottom: 14px; color: rgba(255, 255, 255, 0.35); font-size: var(--fs-small); }
</style>
