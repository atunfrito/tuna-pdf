<script>
  // Segunda barra: herramientas de anotar (las del prototipo de tuna-read),
  // color y grosor, y a la derecha deshacer, organizar, imprimir y guardar.
  import {
    MousePointer2, Hand, Highlighter, Underline, Strikethrough, StickyNote, Type, PenLine, Square, Circle, MoveUpRight, Minus,
    Eraser, Signature, Undo2, Redo2, LayoutGrid, Printer, Save, ChevronDown, Ruler, SquareX, Check, X,
  } from "@lucide/svelte";
  import Segmentado from "./Segmentado.svelte";
  import { doc, deshacer, guardar, cambiar, avisar } from "../lib/pdf.svelte.js";
  import { ajustes, guardar as guardarAjustes } from "../lib/ajustes.svelte.js";
  import { t } from "../lib/i18n.svelte.js";

  let { p, onimprimir, onfirma } = $props();

  const FORMAS = { rect: Square, circulo: Circle, flecha: MoveUpRight, linea: Minus };
  const COLORES = ["#f5c518", "#c8102e", "#2f7a4c", "#b7791f", "#1b1a19"];
  let menuFormas = $state(false);

  const herramientas = $derived([
    { id: "seleccionar", icono: MousePointer2, titulo: t("Seleccionar texto (V)") },
    { id: "mano", icono: Hand, titulo: t("Mano (Espacio)") },
    null,
    { id: "resaltar", icono: Highlighter, titulo: t("Resaltar (H)") },
    { id: "subrayar", icono: Underline, titulo: t("Subrayar (U)") },
    { id: "tachar", icono: Strikethrough, titulo: t("Tachar (S)") },
    { id: "nota", icono: StickyNote, titulo: t("Nota (N)") },
    { id: "texto", icono: Type, titulo: t("Texto (T)") },
    { id: "dibujar", icono: PenLine, titulo: t("Dibujar (P)") },
  ]);

  function elegir(id) {
    doc.herramienta = doc.herramienta === id && id !== "seleccionar" ? "seleccionar" : id;
  }
  const poner = (k, v) => ((ajustes[k] = v), guardarAjustes());
  const FormaIcono = $derived(FORMAS[ajustes.forma]);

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
    {#each herramientas as h}
      {#if h}
        <button type="button" class="ico" class:activo={doc.herramienta === h.id} title={h.titulo} onclick={() => elegir(h.id)}>
          <h.icono size={16} strokeWidth={1.75} />
        </button>
      {:else}
        <span class="sep"></span>
      {/if}
    {/each}
    <span class="pop">
      <button type="button" class="ico forma" class:activo={doc.herramienta === "forma"} title={t("Formas (R)")} onclick={() => elegir("forma")}>
        <FormaIcono size={16} strokeWidth={1.75} />
      </button>
      <button type="button" class="ico mas" title={t("Formas (R)")} onclick={() => (menuFormas = !menuFormas)}><ChevronDown size={12} strokeWidth={2} /></button>
      {#if menuFormas}
        <div class="fondo" onclick={() => (menuFormas = false)} role="presentation"></div>
        <div class="menu flotante">
          {#each [["rect", t("Rectángulo")], ["circulo", t("Círculo")], ["flecha", t("Flecha")], ["linea", t("Línea")]] as [k, n]}
            {@const I = FORMAS[k]}
            <button type="button" class="op" class:marcada={ajustes.forma === k} onclick={() => (poner("forma", k), (doc.herramienta = "forma"), (menuFormas = false))}>
              <I size={15} strokeWidth={1.75} /><span class="txt">{n}</span>
            </button>
          {/each}
        </div>
      {/if}
    </span>
    <button type="button" class="ico" class:activo={doc.herramienta === "tachar_seguro"} title={t("Tachado seguro (X)")} onclick={() => elegir("tachar_seguro")}><SquareX size={16} strokeWidth={1.75} /></button>
    <button type="button" class="ico" class:activo={doc.herramienta === "medir"} title={t("Medir (M)")} onclick={() => elegir("medir")}><Ruler size={16} strokeWidth={1.75} /></button>
    <button type="button" class="ico" class:activo={doc.herramienta === "goma"} title={t("Goma (E)")} onclick={() => elegir("goma")}><Eraser size={16} strokeWidth={1.75} /></button>
    <button type="button" class="ico" class:activo={doc.herramienta === "firmar"} title={t("Firmar (F)")} onclick={() => (ajustes.firma ? elegir("firmar") : onfirma())}>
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
        <input class="campo num" type="number" min="1" step="1" value={ajustes.escala || 1} onchange={(e) => poner("escala", Math.max(1, Number(e.target.value) || 1))} />
      </label>
      <span class="aviso-t">{t("Shift para medir un área")}</span>
      {#if p.medidas.length}<button type="button" class="boton" onclick={() => (p.medidas = [])}>{t("Borrar medidas")}</button>{/if}
    {:else}
    <span class="sep"></span>
    <div class="colores" role="radiogroup" aria-label={t("Color")}>
      {#each COLORES as c}
        <button type="button" class="color" class:elegido={ajustes.color === c} style:background={c} aria-label={c} role="radio" aria-checked={ajustes.color === c} onclick={() => poner("color", c)}></button>
      {/each}
    </div>
    <span class="grosor" title={t("Grosor")}>
      <Segmentado
        opciones={[1, 2, 4].map((g) => ({ valor: g, etiqueta: String(g) }))}
        valor={ajustes.grosor}
        onelegir={(g) => poner("grosor", g)}
        ancho={26}
        alto={22}
        fuente="600 11px"
      />
    </span>
    {/if}
  </div>

  <div class="grupo derecha">
    <button type="button" class="ico" title={t("Deshacer (Ctrl Z)")} disabled={!p.estado.deshacer} onclick={() => deshacer(p)}><Undo2 size={16} strokeWidth={1.75} /></button>
    <button type="button" class="ico" title={t("Rehacer (Ctrl Y)")} disabled={!p.estado.rehacer} onclick={() => deshacer(p, true)}><Redo2 size={16} strokeWidth={1.75} /></button>
    <span class="sep"></span>
    <button type="button" class="ico" class:activo={doc.organizar} title={t("Organizar páginas (Ctrl G)")} onclick={() => (doc.organizar = !doc.organizar)}><LayoutGrid size={16} strokeWidth={1.75} /></button>
    <button type="button" class="ico" title={t("Imprimir (Ctrl P)")} onclick={onimprimir}><Printer size={16} strokeWidth={1.75} /></button>
    <button type="button" class="boton" class:principal={p.estado.sucio} title={t("Guardar (Ctrl S)")} onclick={() => guardar(p)} disabled={!p.estado.sucio}>
      <Save size={14} strokeWidth={2} />{t("Guardar")}
    </button>
  </div>
</div>

<style>
  .barra {
    height: 44px; flex: none; display: flex; align-items: center; gap: 8px; padding: 0 12px;
    background: var(--win); border-bottom: 1px solid var(--line); overflow-x: auto; scrollbar-width: none;
  }
  .grupo { display: flex; align-items: center; gap: 2px; }
  .derecha { margin-left: auto; }
  .pop { position: relative; display: flex; align-items: center; }
  .forma { border-radius: 999px 0 0 999px; padding-right: 3px; }
  .mas { min-width: 16px; padding: 0 3px; border-radius: 0 999px 999px 0; }
  .fondo { position: fixed; inset: 0; z-index: 20; }
  .menu { position: absolute; top: 36px; left: 0; z-index: 21; min-width: 170px; padding: 5px; display: flex; flex-direction: column; }
  .colores { display: flex; gap: 5px; padding: 0 4px; }
  .color { width: 18px; height: 18px; padding: 0; border-radius: 50%; border: 0; box-shadow: inset 0 0 0 1px var(--line2); transition: transform .15s; }
  .color:hover { transform: scale(1.1); }
  .color.elegido { box-shadow: 0 0 0 2px var(--win), 0 0 0 3.5px var(--ink); }
  .grosor { margin-left: 6px; display: flex; }
  .aviso-t { font-size: var(--fs-small); color: var(--ink2); white-space: nowrap; padding: 0 6px; }
  .escala { display: flex; align-items: center; gap: 6px; font-size: var(--fs-small); color: var(--ink2); }
  .escala input { width: 72px; height: 26px; }
</style>
