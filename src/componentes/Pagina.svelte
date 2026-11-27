<script>
  // Una página del visor. Debajo, una copia pequeña que llega al momento; encima,
  // la de alta resolución, que solo se cambia cuando la nueva ya está lista
  // (así al hacer zoom no hay parpadeo: se ve la anterior estirada un instante).
  import { urlPagina } from "../lib/pdf.svelte.js";

  let { id, i, w, h, pt, escala, x, y } = $props();

  // Copia de fondo: unos 320 px de ancho de pantalla.
  const base = $derived(urlPagina(id, i, Math.min(1, 320 / pt.w)));
  let alta = $state("");

  $effect(() => {
    const url = urlPagina(id, i, escala);
    if (url === alta) return;
    const img = new Image();
    img.src = url;
    let vivo = true;
    img.decode().then(() => vivo && (alta = url), () => {});
    return () => (vivo = false);
  });
</script>

<div class="hoja" style="left:{x}px; top:{y}px; width:{w}px; height:{h}px" data-pagina={i}>
  <img src={base} alt="" draggable="false" />
  {#if alta}<img src={alta} alt="" draggable="false" />{/if}
</div>

<style>
  .hoja { position: absolute; background: #fff; box-shadow: var(--hoja); border-radius: 2px; overflow: hidden; }
  img { position: absolute; inset: 0; width: 100%; height: 100%; display: block; image-rendering: auto; }
</style>
