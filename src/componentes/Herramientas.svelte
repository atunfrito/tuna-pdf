<script>
  // Segunda barra: solo lo esencial para anotar. Cada herramienta recuerda su
  // color (el resaltador amarillo, el boli rojo…) y el color que se elige es
  // justo el que se pinta. Lo menos usado (tachado seguro, medir, organizar,
  // imprimir) va en el menú «Más» y en Ctrl K.
  import {
    MousePointer2, Highlighter, Underline, StickyNote, Type, PenLine, Square, Circle, MoveUpRight, Minus,
    Eraser, Signature, Undo2, Redo2, Save, ChevronDown, Check, X,
  } from "@lucide/svelte";
  import Segmentado from "./Segmentado.svelte";
  import { doc, deshacer, guardar, cambiar, avisar } from "../lib/pdf.svelte.js";
  import { ajustes, guardar as guardarAjustes, colorDe } from "../lib/ajustes.svelte.js";
  import { t } from "../lib/i18n.svelte.js";

  let { p, onfirma } = $props();

  const FORMAS = { rect: Square, circulo: Circle, flecha: MoveUpRight, linea: Minus };
  const COLORES = ["#f5c518", "#c8102e", "#2f7a4c", "#1d4ed8", "#1b1a19"];
  let menuFormas = $state(null); // posición del menú (fixed) o null

  const herramientas = $derived([
    { id: "resaltar", icono: Highlighter, titulo: t("Resaltar (H)") },
    { id: "subrayar", icono: Underline, titulo: t("Subrayar (U)") },
    { id: "nota", icono: StickyNote, titulo: t("Nota (N)") },
    { id: "texto", icono: Type, titulo: t("Texto (T)") },
    { id: "dibujar", icono: PenLine, titulo: t("Dibujar (P)") },
  ]);
  const conColor = $derived(["resaltar", "subrayar", "tachar", "nota", "texto", "dibujar", "forma"].includes(doc.herramienta));
  const conGrosor = $derived(["dibujar", "forma"].includes(doc.herramienta));

  function elegir(id) {
    doc.herramienta = doc.herramienta === id && id !== "seleccionar" ? "seleccionar" : id;
  }
  function ponerColor(c) {
    ajustes.colores = { ...ajustes.colores, [doc.herramienta]: c };
    guardarAjustes();
  }
  function abrirFormas(e) {
    const r = e.currentTarget.getBoundingClientRect();
    menuFormas = menuFormas ? null : { x: r.left - 30, y: r.bottom + 6 };
  }
  function elegirForma(k) {
    ajustes.forma = k;
    guardarAjustes();
    doc.herramienta = "forma";
    menuFormas = null;
  }
  const FormaIcono = $derived(FORMAS[ajustes.forma] ?? Square);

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

<div class="barra">
  <div class="grupo">
    <button type="button" class="ico" class:activo={doc.herramienta === "seleccionar"} title={t("Seleccionar texto (V)")} onclick={() => elegir("seleccionar")}>
      <MousePointer2 size={16} strokeWidth={1.75} />
    </button>
    <span class="sep"></span>
    {#each herramientas as h}
      <button type="button" class="ico" class:activo={doc.herramienta === h.id} title={h.titulo} onclick={() => elegir(h.id)}>
        <h.icono size={16} strokeWidth={1.75} />
      </button>
    {/each}
    <span class="forma-par" class:activo={doc.herramienta === "forma"}>
      <button type="button" class="ico forma" title={t("Formas (R)")} onclick={() => elegir("forma")}><FormaIcono size={16} strokeWidth={1.75} /></button>
      <button type="button" class="ico mas" title={t("Elegir forma")} onclick={abrirFormas}><ChevronDown size={12} strokeWidth={2} /></button>
    </span>
    <button type="button" class="ico" class:activo={doc.herramienta === "goma"} title={t("Goma (E)")} onclick={() => elegir("goma")}><Eraser size={16} strokeWidth={1.75} /></button>
    <button type="button" class="ico" class:activo={doc.herramienta === "firmar"} title={t("Firmar (F)")} onclick={() => (ajustes.firma?.trazos?.length ? elegir("firmar") : onfirma())}>
      <Signature size={16} strokeWidth={1.75} />
    </button>

    {#if doc.herramienta === "tachar_seguro" || pendientes}
      <span class="sep"></span>
      <span class="aviso-t">{pendientes ? t("{n} zonas", { n: pendientes }) : t("Marca las zonas que quieres borrar")}</span>
      {#if pendientes}
        <button type="button" class="boton principal" onclick={aplicarTachado} disabled={tachando}><Check size={14} strokeWidth={2} />{t("Aplicar tachado")}</button>
        <button type="button" class="ico" title={t("Cancelar")} onclick={() => (p.tachones = {})}><X size={15} strokeWidth={1.75} /></button>
      {/if}
    {:else if doc.herramienta === "medir"}
      <span class="sep"></span>
      <label class="escala" title={t("Escala del plano")}>1 :
        <input class="campo num" type="number" min="1" step="1" value={ajustes.escala || 1} onchange={(e) => ((ajustes.escala = Math.max(1, Number(e.target.value) || 1)), guardarAjustes())} />
      </label>
      <span class="aviso-t">{t("Shift para medir un área")}</span>
      {#if p.medidas.length}<button type="button" class="boton" onclick={() => (p.medidas = [])}>{t("Borrar medidas")}</button>{/if}
    {:else if conColor}
      <span class="sep"></span>
      <div class="colores" role="radiogroup" aria-label={t("Color")}>
        {#each COLORES as c}
          {@const elegido = colorDe(doc.herramienta).toLowerCase() === c}
          <button type="button" class="color" class:elegido style:background={c} aria-label={c} role="radio" aria-checked={elegido} onclick={() => ponerColor(c)}></button>
        {/each}
      </div>
      {#if conGrosor}
        <span class="grosor" title={t("Grosor")}>
          <Segmentado
            opciones={[1, 2, 4].map((g) => ({ valor: g, etiqueta: String(g) }))}
            valor={ajustes.grosor}
            onelegir={(g) => ((ajustes.grosor = g), guardarAjustes())}
            ancho={26}
            alto={22}
            fuente="600 11px"
          />
        </span>
      {/if}
    {/if}
  </div>

  <div class="grupo derecha">
    <button type="button" class="ico" title={t("Deshacer (Ctrl Z)")} disabled={!p.estado.deshacer} onclick={() => deshacer(p)}><Undo2 size={16} strokeWidth={1.75} /></button>
    <button type="button" class="ico" title={t("Rehacer (Ctrl Y)")} disabled={!p.estado.rehacer} onclick={() => deshacer(p, true)}><Redo2 size={16} strokeWidth={1.75} /></button>
    <button type="button" class="boton" class:principal={p.estado.sucio} title={t("Guardar (Ctrl S)")} onclick={() => guardar(p)} disabled={!p.estado.sucio}>
      <Save size={14} strokeWidth={2} />{t("Guardar")}
    </button>
  </div>
</div>

{#if menuFormas}
  <div class="fondo" onclick={() => (menuFormas = null)} role="presentation"></div>
  <div class="menu flotante" style="left:{menuFormas.x}px; top:{menuFormas.y}px">
    {#each [["rect", t("Rectángulo")], ["circulo", t("Círculo")], ["flecha", t("Flecha")], ["linea", t("Línea")]] as [k, n]}
      {@const I = FORMAS[k]}
      <button type="button" class="op" class:marcada={ajustes.forma === k} onclick={() => elegirForma(k)}>
        <I size={15} strokeWidth={1.75} /><span class="txt">{n}</span>
      </button>
    {/each}
  </div>
{/if}

<style>
  .barra {
    height: 44px; flex: none; display: flex; align-items: center; gap: 8px; padding: 0 12px;
    background: var(--win); border-bottom: 1px solid var(--line); min-width: 0;
  }
  .grupo { display: flex; align-items: center; gap: 2px; min-width: 0; }
  .derecha { margin-left: auto; gap: 4px; }
  .forma-par { display: flex; align-items: center; border-radius: 999px; transition: background-color .15s; }
  .forma-par.activo { background: var(--chip); }
  .forma-par.activo .ico { color: var(--ink); }
  .forma { border-radius: 999px 0 0 999px; padding-right: 3px; }
  .mas { min-width: 18px; padding: 0 4px 0 2px; border-radius: 0 999px 999px 0; }
  .fondo { position: fixed; inset: 0; z-index: 30; }
  .menu { position: fixed; z-index: 31; min-width: 170px; padding: 5px; display: flex; flex-direction: column; }
  .colores { display: flex; gap: 6px; padding: 0 4px; }
  .color { width: 18px; height: 18px; padding: 0; border-radius: 50%; border: 0; box-shadow: inset 0 0 0 1px var(--line2); transition: transform .15s; }
  .color:hover { transform: scale(1.12); }
  .color.elegido { box-shadow: 0 0 0 2px var(--win), 0 0 0 3.5px var(--ink); }
  .grosor { margin-left: 6px; display: flex; }
  .aviso-t { font-size: var(--fs-small); color: var(--ink2); white-space: nowrap; padding: 0 6px; }
  .escala { display: flex; align-items: center; gap: 6px; font-size: var(--fs-small); color: var(--ink2); }
  .escala input { width: 72px; height: 26px; }
</style>
