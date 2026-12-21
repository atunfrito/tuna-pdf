<script>
  // Una página del visor. Debajo, una copia pequeña que llega al momento; encima,
  // la nítida, que solo se cambia cuando la nueva ya está lista (sin parpadeo al
  // hacer zoom). Con zoom muy grande, la nítida va en trozos de 1024 px y solo
  // se piden los que se ven. Encima de todo: búsqueda, selección y enlaces.
  import { urlPagina } from "../lib/pdf.svelte.js";

  let { p, i, w, h, x, y, escala, visible, resultados = [], actual = -1, sel = [], enlaces = [], esc } = $props();

  const pt = $derived(p.paginas[i]);
  const TROZO = 1024;
  const MAX_LADO = 4096;

  const base = $derived(urlPagina(p, i, Math.min(1, 360 / pt.w)));
  const devW = $derived(Math.round(pt.w * escala));
  const devH = $derived(Math.round(pt.h * escala));
  const enTrozos = $derived(devW > MAX_LADO || devH > MAX_LADO);

  let alta = $state("");
  $effect(() => {
    if (enTrozos) return;
    const url = urlPagina(p, i, escala);
    if (url === alta) return;
    const img = new Image();
    img.src = url;
    let vivo = true;
    img.decode().then(() => vivo && (alta = url), () => {});
    return () => (vivo = false);
  });

  // Trozos que tocan la parte visible (en px de pantalla de la imagen).
  const trozos = $derived.by(() => {
    if (!enTrozos || !visible) return [];
    const k = devW / w; // px de imagen por px de CSS
    const x0 = Math.max(0, Math.floor((visible[0] * k) / TROZO)), x1 = Math.min(Math.ceil(devW / TROZO), Math.ceil((visible[2] * k) / TROZO));
    const y0 = Math.max(0, Math.floor((visible[1] * k) / TROZO)), y1 = Math.min(Math.ceil(devH / TROZO), Math.ceil((visible[3] * k) / TROZO));
    const out = [];
    for (let ty = y0; ty < y1; ty++)
      for (let tx = x0; tx < x1; tx++) {
        const tw = Math.min(TROZO, devW - tx * TROZO), th = Math.min(TROZO, devH - ty * TROZO);
        out.push({ url: urlPagina(p, i, escala, [tx * TROZO, ty * TROZO, tw, th]), l: (tx * TROZO) / k, t: (ty * TROZO) / k, w: tw / k, h: th / k });
      }
    return out;
  });
</script>

<div class="hoja" style="left:{x}px; top:{y}px; width:{w}px; height:{h}px" data-pagina={i}>
  <img src={base} alt="" draggable="false" />
  {#if enTrozos}
    {#each trozos as tr (tr.url)}
      <img class="trozo" src={tr.url} alt="" draggable="false" style="left:{tr.l}px; top:{tr.t}px; width:{tr.w}px; height:{tr.h}px" />
    {/each}
  {:else if alta}
    <img src={alta} alt="" draggable="false" />
  {/if}
  {#each resultados as r, k}
    {#each r.rects as q}
      <span class="hit" class:actual={r.indice === actual} style="left:{q[0] * esc - 1}px; top:{q[1] * esc - 1}px; width:{(q[2] - q[0]) * esc + 2}px; height:{(q[3] - q[1]) * esc + 2}px"></span>
    {/each}
  {/each}
  {#each sel as q}
    <span class="sel" style="left:{q[0] * esc}px; top:{q[1] * esc}px; width:{(q[2] - q[0]) * esc}px; height:{(q[3] - q[1]) * esc}px"></span>
  {/each}
  {#each enlaces as e}
    <span class="enlace" data-enlace={JSON.stringify(e)} style="left:{e.r[0] * esc}px; top:{e.r[1] * esc}px; width:{(e.r[2] - e.r[0]) * esc}px; height:{(e.r[3] - e.r[1]) * esc}px" title={e.url ?? ""}></span>
  {/each}
</div>

<style>
  .hoja { position: absolute; background: #fff; box-shadow: var(--hoja); border-radius: 2px; overflow: hidden; }
  img { position: absolute; inset: 0; width: 100%; height: 100%; display: block; pointer-events: none; }
  img.trozo { inset: auto; }
  .hit, .sel, .enlace { position: absolute; }
  .hit { background: rgba(245, 197, 24, 0.42); mix-blend-mode: multiply; border-radius: 2px; pointer-events: none; }
  .hit.actual { background: rgba(245, 197, 24, 0.75); outline: 2px solid #1b1a19; outline-offset: 1px; }
  /* La selección con el acento, como el ::selection de tuna-fonts. */
  .sel { background: rgba(200, 16, 46, 0.24); mix-blend-mode: multiply; pointer-events: none; }
  .enlace { cursor: pointer; }
</style>
