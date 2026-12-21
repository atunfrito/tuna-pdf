<script>
  // Paleta flotante y vertical encima del documento (como la de PdfCraft): las
  // herramientas para anotar. A su lado salen el color y el grosor cuando la
  // herramienta los usa, y arriba, la barra del tachado seguro o de medir.
  import {
    MousePointer2, Hand, Highlighter, Underline, StickyNote, Type, PenLine, Square, Circle, MoveUpRight, Minus,
    Eraser, Signature, Check, X, ChevronRight,
  } from "@lucide/svelte";
  import Segmentado from "./Segmentado.svelte";
  import Menu from "./Menu.svelte";
  import { doc, cambiar, avisar } from "../lib/pdf.svelte.js";
  import { ajustes, guardar as guardarAjustes, colorDe } from "../lib/ajustes.svelte.js";
  import { t } from "../lib/i18n.svelte.js";

  let { p, onfirma, completa = true } = $props();

  const FORMAS = { rect: Square, circulo: Circle, flecha: MoveUpRight, linea: Minus };
  const COLORES = ["#f5c518", "#c8102e", "#2f7a4c", "#1d4ed8", "#1b1a19"];
  let menuFormas = $state(null);

  const grupos = $derived([
    [
      { id: "seleccionar", icono: MousePointer2, titulo: t("Seleccionar texto (V)") },
      { id: "mano", icono: Hand, titulo: t("Mano (Espacio)") },
    ],
    ...(completa
      ? [
          [
            { id: "nota", icono: StickyNote, titulo: t("Nota (N)") },
            { id: "resaltar", icono: Highlighter, titulo: t("Resaltar (H)") },
            { id: "subrayar", icono: Underline, titulo: t("Subrayar (U)") },
            { id: "texto", icono: Type, titulo: t("Texto (T)") },
            { id: "dibujar", icono: PenLine, titulo: t("Dibujar (P)") },
            { id: "forma", icono: FORMAS[ajustes.forma] ?? Square, titulo: t("Formas (R)"), menu: true },
            { id: "goma", icono: Eraser, titulo: t("Goma (E)") },
          ],
          [{ id: "firmar", icono: Signature, titulo: t("Firmar (F)") }],
        ]
      : []),
  ]);
  const conColor = $derived(["resaltar", "subrayar", "tachar", "nota", "texto", "dibujar", "forma"].includes(doc.herramienta));
  const conGrosor = $derived(["dibujar", "forma"].includes(doc.herramienta));

  function elegir(h, e) {
    if (h.id === "firmar" && !ajustes.firma?.trazos?.length) return onfirma();
    if (h.menu && doc.herramienta === h.id) {
      const r = e.currentTarget.getBoundingClientRect();
      menuFormas = { x: r.right + 8, y: r.top };
      return;
    }
    doc.herramienta = doc.herramienta === h.id && h.id !== "seleccionar" ? "seleccionar" : h.id;
  }
  function abrirFormas(e) {
    e.stopPropagation();
    const r = e.currentTarget.parentElement.getBoundingClientRect();
    menuFormas = menuFormas ? null : { x: r.right + 8, y: r.top };
  }
  function ponerColor(c) {
    ajustes.colores = { ...ajustes.colores, [doc.herramienta]: c };
    guardarAjustes();
  }

  // Tachado seguro: se marcan zonas y se aplican todas de una vez.
  const pendientes = $derived(Object.values(p.tachones).reduce((n, l) => n + l.length, 0));
  let tachando = $state(false);
  async function aplicarTachado() {
    tachando = true;
    const paginas = Object.keys(p.tachones).map(Number).sort((a, b) => a - b);
    for (const pg of paginas) await cambiar(p, "redactar", { p: pg, rects: p.tachones[pg] });
    p.tachones = {};
    tachando = false;
    doc.herramienta = "seleccionar";
    avisar(t("Tachado aplicado"), "ok", t("Guarda para que sea definitivo."));
  }
</script>

<div class="paleta">
  {#each grupos as g, k}
    {#if k}<span class="raya"></span>{/if}
    {#each g as h (h.id)}
      <span class="hueco-h">
        <button type="button" class="ico" class:activo={doc.herramienta === h.id} title={h.titulo} onclick={(e) => elegir(h, e)}>
          <h.icono size={17} strokeWidth={1.75} />
        </button>
        {#if h.menu}
          <button type="button" class="esquina" title={t("Elegir forma")} aria-label={t("Elegir forma")} onclick={abrirFormas}><ChevronRight size={9} strokeWidth={2.4} /></button>
        {/if}
      </span>
    {/each}
  {/each}
</div>

{#if conColor && completa}
  <div class="opciones" role="toolbar" aria-label={t("Color")}>
    {#each COLORES as c}
      {@const elegido = colorDe(doc.herramienta).toLowerCase() === c}
      <button type="button" class="color" class:elegido style:background={c} aria-label={c} aria-pressed={elegido} onclick={() => ponerColor(c)}></button>
    {/each}
    {#if conGrosor}
      <span class="raya-v"></span>
      <Segmentado
        opciones={[1, 2, 4].map((g) => ({ valor: g, etiqueta: String(g) }))}
        valor={ajustes.grosor}
        onelegir={(g) => ((ajustes.grosor = g), guardarAjustes())}
        ancho={26}
        alto={22}
        fuente="600 11px"
        etiqueta={t("Grosor")}
      />
    {/if}
  </div>
{/if}

{#if doc.herramienta === "tachar_seguro" || pendientes}
  <div class="contexto">
    <span class="aviso-t">{pendientes ? t("{n} zonas", { n: pendientes }) : t("Marca las zonas que quieres borrar")}</span>
    {#if pendientes}
      <button type="button" class="boton principal" onclick={aplicarTachado} disabled={tachando}><Check size={14} strokeWidth={2} />{t("Aplicar tachado")}</button>
    {/if}
    <button type="button" class="cerrar" title={t("Cancelar")} onclick={() => ((p.tachones = {}), (doc.herramienta = "seleccionar"))}><X size={13} strokeWidth={2} /></button>
  </div>
{:else if doc.herramienta === "firmar" && ajustes.firma?.trazos?.length}
  <div class="contexto">
    <svg class="mini-firma" viewBox="-0.05 -0.05 1.1 {ajustes.firma.proporcion + 0.1}" aria-hidden="true">
      {#each ajustes.firma.trazos as l}<polyline points={l.map((q) => q.join(",")).join(" ")} />{/each}
    </svg>
    <span class="aviso-t suave">{t("Haz clic donde quieras poner tu firma")}</span>
    <button type="button" class="boton" onclick={onfirma}>{t("Cambiar firma")}</button>
    <button type="button" class="cerrar" title={t("Cerrar")} onclick={() => (doc.herramienta = "seleccionar")}><X size={13} strokeWidth={2} /></button>
  </div>
{:else if doc.herramienta === "medir"}
  <div class="contexto">
    <span class="aviso-t">{t("Medir")}</span>
    <label class="escala" title={t("Escala del plano")}>1 :
      <input class="campo num" type="number" min="1" step="1" value={ajustes.escala || 1} onchange={(e) => ((ajustes.escala = Math.max(1, Number(e.target.value) || 1)), guardarAjustes())} />
    </label>
    <span class="aviso-t suave">{t("Shift para medir un área")}</span>
    {#if p.medidas.length}<button type="button" class="boton" onclick={() => (p.medidas = [])}>{t("Borrar medidas")}</button>{/if}
    <button type="button" class="cerrar" title={t("Cerrar")} onclick={() => (doc.herramienta = "seleccionar")}><X size={13} strokeWidth={2} /></button>
  </div>
{/if}

{#if menuFormas}
  <Menu
    x={menuFormas.x}
    y={menuFormas.y}
    ancho={170}
    oncerrar={() => (menuFormas = null)}
    opciones={[["rect", t("Rectángulo")], ["circulo", t("Círculo")], ["flecha", t("Flecha")], ["linea", t("Línea")]].map(([k, n]) => ({
      texto: n,
      icono: FORMAS[k],
      marcada: ajustes.forma === k,
      accion: () => ((ajustes.forma = k), guardarAjustes(), (doc.herramienta = "forma")),
    }))}
  />
{/if}

<style>
  /* Paleta: pastilla vertical flotante arriba a la izquierda del documento. */
  .paleta {
    position: absolute; top: 14px; left: 14px; z-index: 7; display: flex; flex-direction: column; align-items: center; gap: 2px; padding: 5px;
    border-radius: 14px; background: var(--win); box-shadow: 0 12px 30px rgba(0, 0, 0, 0.16), 0 0 0 1px var(--line2); animation: tf-up .2s ease-out;
  }
  .paleta .ico { width: 34px; height: 34px; padding: 0; border-radius: 10px; }
  .paleta .ico.activo :global(svg) { animation: tr-salta .28s cubic-bezier(.3, 1.6, .5, 1); }
  @keyframes tr-salta { 0% { scale: .7; } 100% { scale: 1; } }
  .hueco-h { position: relative; display: flex; }
  .esquina {
    position: absolute; right: -1px; bottom: -1px; width: 14px; height: 14px; padding: 0; border: 0; border-radius: 4px;
    background: transparent; color: var(--ink3); display: grid; place-items: center;
  }
  .esquina:hover { color: var(--ink); background: var(--chip); }
  .raya { width: 22px; height: 1px; background: var(--line2); margin: 4px 0; }

  /* Opciones de la herramienta: al lado de la paleta. */
  .opciones {
    position: absolute; top: 14px; left: 68px; z-index: 7; display: flex; align-items: center; gap: 7px; padding: 7px 10px;
    border-radius: 999px; background: var(--win); box-shadow: 0 12px 30px rgba(0, 0, 0, 0.16), 0 0 0 1px var(--line2); animation: tf-up .15s ease-out;
  }
  .color { width: 18px; height: 18px; padding: 0; border-radius: 50%; border: 0; box-shadow: inset 0 0 0 1px var(--line2); transition: transform .15s; }
  .color:hover { transform: scale(1.12); }
  .color.elegido { box-shadow: 0 0 0 2px var(--win), 0 0 0 3.5px var(--ink); }
  .raya-v { width: 1px; height: 18px; background: var(--line2); margin: 0 2px; }

  /* Barra de contexto: arriba y centrada, como la de páginas seleccionadas de PdfCraft. */
  .contexto {
    position: absolute; top: 14px; left: 50%; translate: -50% 0; z-index: 7; display: flex; align-items: center; gap: 10px; padding: 6px 6px 6px 16px;
    border-radius: 999px; background: var(--win); box-shadow: 0 12px 30px rgba(0, 0, 0, 0.16), 0 0 0 1px var(--line2); white-space: nowrap; animation: tf-up .15s ease-out;
  }
  .aviso-t { font: 600 var(--fs-small) var(--sans); color: var(--ink); }
  .aviso-t.suave { font-weight: 500; color: var(--ink2); }
  .mini-firma { width: 70px; height: 26px; }
  .mini-firma polyline { fill: none; stroke: var(--ink); stroke-width: 0.03; stroke-linecap: round; stroke-linejoin: round; }
  .escala { display: flex; align-items: center; gap: 6px; font-size: var(--fs-small); color: var(--ink2); }
  .escala input { width: 70px; height: 26px; }
</style>
