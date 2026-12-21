<script>
  // Dibujar la firma una vez; se guarda (normalizada) y luego se pone con un clic.
  import { X } from "@lucide/svelte";
  import { ajustes, guardar } from "../lib/ajustes.svelte.js";
  import { doc } from "../lib/pdf.svelte.js";
  import { t } from "../lib/i18n.svelte.js";

  let { oncerrar } = $props();
  const W = 460, H = 180;
  // Si ya hay una firma guardada, se enseña (encajada en el recuadro) para usarla
  // tal cual o borrarla y dibujar otra.
  function cargada() {
    const f = ajustes.firma;
    if (!f?.trazos?.length) return [];
    const ancho = Math.min(W - 80, (H - 50) / Math.max(0.05, f.proporcion));
    const x0 = (W - ancho) / 2, y0 = (H - ancho * f.proporcion) / 2 - 10;
    return f.trazos.map((l) => l.map(([x, y]) => [x0 + x * ancho, y0 + y * ancho]));
  }
  let trazos = $state(cargada());
  let actual = null;
  let svg;

  function punto(e) {
    const r = svg.getBoundingClientRect();
    return [((e.clientX - r.left) / r.width) * W, ((e.clientY - r.top) / r.height) * H];
  }
  function abajo(e) {
    svg.setPointerCapture(e.pointerId);
    // Se trabaja sobre el trazo que ya está dentro del estado (el proxy), no sobre
    // una copia: si no, solo se guardaba el primer punto de cada trazo.
    trazos.push([punto(e)]);
    actual = trazos[trazos.length - 1];
  }
  function mover(e) {
    if (!actual) return;
    actual.push(punto(e));
  }

  function usar() {
    const validos = trazos.filter((l) => l.length > 1);
    const pts = validos.flat();
    if (!pts.length) return;
    const x0 = Math.min(...pts.map((p) => p[0])), x1 = Math.max(...pts.map((p) => p[0]));
    const y0 = Math.min(...pts.map((p) => p[1])), y1 = Math.max(...pts.map((p) => p[1]));
    const ancho = Math.max(1, x1 - x0);
    ajustes.firma = {
      trazos: validos.map((l) => l.map(([x, y]) => [(x - x0) / ancho, (y - y0) / ancho])),
      proporcion: Math.max(0.05, (y1 - y0) / ancho),
    };
    guardar();
    doc.herramienta = "firmar";
    oncerrar();
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && oncerrar()} />

<div class="velo" onclick={(e) => e.target === e.currentTarget && oncerrar()} role="presentation">
  <div class="modal caja">
    <div class="cab">
      <h2>{t("Tu firma")}</h2>
      <button type="button" class="cerrar" aria-label={t("Cerrar")} onclick={oncerrar}><X size={13} strokeWidth={2} /></button>
    </div>
    <p class="pista">{t("Firma con el ratón o el lápiz")}</p>
    <svg bind:this={svg} viewBox="0 0 {W} {H}" onpointerdown={abajo} onpointermove={mover} onpointerup={() => (actual = null)} role="presentation">
      <line x1="30" x2={W - 30} y1={H - 40} y2={H - 40} class="guia" />
      {#each trazos as l}
        <polyline points={l.map((p) => p.join(",")).join(" ")} />
      {/each}
    </svg>
    <div class="pie">
      <button type="button" class="boton" onclick={() => (trazos = [])}>{t("Borrar")}</button>
      <span class="hueco"></span>
      <button type="button" class="boton" onclick={oncerrar}>{t("Cancelar")}</button>
      <button type="button" class="boton principal" disabled={!trazos.length} onclick={usar}>{t("Usar firma")}</button>
    </div>
  </div>
</div>

<style>
  .caja { width: 520px; padding: 14px 14px 20px 26px; }
  .pista { margin: 2px 12px 14px 0; }
  svg { width: 100%; height: auto; display: block; background: var(--field); border-radius: 10px; box-shadow: inset 0 0 0 1px var(--line2); cursor: crosshair; touch-action: none; }
  polyline { fill: none; stroke: var(--ink); stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round; }
  .guia { stroke: var(--line2); stroke-dasharray: 4 5; }
  .pie { display: flex; gap: 8px; margin-top: 16px; }
  .hueco { flex: 1; }
</style>
