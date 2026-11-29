<script>
  // Imprimir con el estilo de la app: impresora, copias, qué páginas y color.
  // El trabajo lo hace Rust con la impresión de Windows (src-tauri/src/imprimir.rs).
  import { X, Printer, ChevronDown, Minus, Plus, LoaderCircle, Check } from "@lucide/svelte";
  import Segmentado from "./Segmentado.svelte";
  import { activa, invocar, urlPagina, avisar } from "../lib/pdf.svelte.js";
  import { ajustes, guardar } from "../lib/ajustes.svelte.js";
  import { t } from "../lib/i18n.svelte.js";

  let { oncerrar } = $props();
  const p = activa();
  const n = p.paginas.length;

  let impresoras = $state([]);
  let impresora = $state(ajustes.impresora ?? "");
  let menu = $state(false);
  let copias = $state(1);
  let cuales = $state("todas");
  let rango = $state(`1-${n}`);
  let gris = $state(ajustes.imprimirGris ?? false);
  let progreso = $state(null); // [hechas, total]

  invocar("impresoras").then((r) => {
    impresoras = r.lista;
    if (!impresoras.includes(impresora)) impresora = r.defecto ?? r.lista[0] ?? "";
  });

  /** «1-3, 5, 8-» → índices (0…); null si no se entiende. */
  function leerRango(txt) {
    const out = new Set();
    for (const parte of txt.split(/[,;\s]+/).filter(Boolean)) {
      const m = /^(\d*)\s*-\s*(\d*)$/.exec(parte) ?? /^(\d+)$/.exec(parte);
      if (!m) return null;
      const a = Number(m[1] || 1), b = m[2] === undefined ? a : Number(m[2] || n);
      if (a < 1 || b > n || a > b) return null;
      for (let i = a; i <= b; i++) out.add(i - 1);
    }
    return out.size ? [...out].sort((x, y) => x - y) : null;
  }
  const paginas = $derived(cuales === "todas" ? p.paginas.map((_, i) => i) : cuales === "esta" ? [p.vista.pagina] : leerRango(rango));
  const hojas = $derived((paginas?.length ?? 0) * copias);

  async function imprimir() {
    if (!paginas || !impresora) return;
    ajustes.impresora = impresora;
    ajustes.imprimirGris = gris;
    guardar();
    const { listen } = await import("@tauri-apps/api/event");
    const quitar = await listen("impresion", (e) => (progreso = e.payload));
    progreso = [0, hojas];
    try {
      await invocar("imprimir", { id: p.id, impresora, paginas, copias, gris, nombre: p.nombre });
      avisar(t("Enviado a la impresora"), "ok", impresora);
      oncerrar();
    } catch (e) {
      avisar(String(e), "err");
      progreso = null;
    } finally {
      quitar();
    }
  }

  const prev = $derived(p.paginas[p.vista.pagina]);
</script>

<div class="velo" onclick={(e) => e.target === e.currentTarget && !progreso && oncerrar()} onkeydown={(e) => e.key === "Escape" && !progreso && oncerrar()} role="presentation">
  <div class="modal caja">
    <div class="vista">
      <div class="hoja" style="aspect-ratio:{prev.w}/{prev.h}">
        <img src={urlPagina(p, p.vista.pagina, 220 / prev.w)} alt="" class:gris draggable="false" />
      </div>
      <span class="num pie-hoja">{t("Página")} {prev.label}</span>
    </div>

    <div class="opciones">
      <div class="cab">
        <h2>{t("Imprimir")}</h2>
        <button type="button" class="ico" aria-label={t("Cerrar")} onclick={oncerrar} disabled={!!progreso}><X size={16} strokeWidth={1.75} /></button>
      </div>

      <div class="fila">
        <span class="etiqueta">{t("Impresora")}</span>
        <span class="pop">
          <button type="button" class="elegir" onclick={() => (menu = !menu)} disabled={!impresoras.length}>
            <Printer size={14} strokeWidth={1.9} /><span class="txt">{impresora || t("No hay impresoras")}</span><ChevronDown size={13} strokeWidth={2} />
          </button>
          {#if menu}
            <div class="fondo" onclick={() => (menu = false)} role="presentation"></div>
            <div class="menu flotante">
              {#each impresoras as i}
                <button type="button" class="op" class:marcada={i === impresora} onclick={() => ((impresora = i), (menu = false))}>
                  <span class="txt">{i}</span>{#if i === impresora}<Check size={14} strokeWidth={2} />{/if}
                </button>
              {/each}
            </div>
          {/if}
        </span>
      </div>

      <div class="fila">
        <span class="etiqueta">{t("Páginas")}</span>
        <Segmentado
          opciones={[{ valor: "todas", etiqueta: t("Todas") }, { valor: "esta", etiqueta: t("Esta") }, { valor: "rango", etiqueta: t("Rango") }]}
          valor={cuales}
          onelegir={(v) => (cuales = v)}
        />
      </div>
      {#if cuales === "rango"}
        <div class="fila sub">
          <input class="campo num" bind:value={rango} placeholder="1-3, 5" class:mal={!paginas} />
          <span class="pista">{paginas ? t("{n} páginas", { n: paginas.length }) : t("Por ejemplo: 1-3, 5")}</span>
        </div>
      {/if}

      <div class="fila">
        <span class="etiqueta">{t("Copias")}</span>
        <span class="copias">
          <button type="button" class="ico" onclick={() => (copias = Math.max(1, copias - 1))} disabled={copias <= 1}><Minus size={14} strokeWidth={2} /></button>
          <span class="num n">{copias}</span>
          <button type="button" class="ico" onclick={() => (copias = Math.min(99, copias + 1))}><Plus size={14} strokeWidth={2} /></button>
        </span>
      </div>

      <div class="fila">
        <span class="etiqueta">{t("Color")}</span>
        <Segmentado opciones={[{ valor: false, etiqueta: t("Color") }, { valor: true, etiqueta: t("Blanco y negro") }]} valor={gris} onelegir={(v) => (gris = v)} />
      </div>

      <div class="pie">
        {#if progreso}
          <span class="pista num"><LoaderCircle size={14} class="gira" /> {progreso[0]} / {progreso[1]}</span>
        {:else}
          <span class="pista num">{t("{n} hojas", { n: hojas })}</span>
        {/if}
        <span class="hueco"></span>
        <button type="button" class="boton" onclick={oncerrar} disabled={!!progreso}>{t("Cancelar")}</button>
        <button type="button" class="boton principal" onclick={imprimir} disabled={!paginas || !impresora || !!progreso}><Printer size={14} strokeWidth={2} />{t("Imprimir")}</button>
      </div>
    </div>
  </div>
</div>

<style>
  .caja { width: 640px; max-width: calc(100vw - 32px); display: flex; overflow: hidden; }
  .vista { width: 230px; flex: none; background: var(--side); display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 10px; padding: 24px 18px; border-right: 1px solid var(--line); }
  .hoja { width: 100%; max-height: 300px; background: #fff; box-shadow: var(--hoja); border-radius: 2px; overflow: hidden; }
  .hoja img { width: 100%; height: 100%; display: block; object-fit: contain; transition: filter .2s; }
  .hoja img.gris { filter: grayscale(1); }
  .pie-hoja { font-size: var(--fs-meta); color: var(--ink3); }
  .opciones { flex: 1; min-width: 0; padding: 20px 22px 18px; display: flex; flex-direction: column; gap: 4px; }
  .cab { display: flex; align-items: center; justify-content: space-between; margin-bottom: 6px; }
  h2 { margin: 0; font-size: var(--fs-title); font-weight: 700; }
  .fila { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 42px; border-bottom: 1px solid var(--line); }
  .fila.sub { justify-content: flex-start; border-bottom: 0; min-height: 36px; }
  .sub input { width: 140px; }
  .sub input.mal { border-color: var(--red); }
  .pop { position: relative; min-width: 0; }
  .elegir {
    max-width: 250px; height: 30px; display: flex; align-items: center; gap: 8px; padding: 0 12px; border: 0; border-radius: 999px;
    background: var(--chip); color: var(--ink); font: 600 var(--fs-small) var(--sans);
  }
  .elegir .txt { min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .fondo { position: fixed; inset: 0; z-index: 50; }
  .menu { position: absolute; right: 0; top: 36px; z-index: 51; min-width: 240px; max-height: 260px; overflow-y: auto; padding: 5px; display: flex; flex-direction: column; }
  .copias { display: flex; align-items: center; gap: 4px; }
  .copias .n { min-width: 26px; text-align: center; font-weight: 600; }
  .pista { color: var(--ink2); font-size: var(--fs-small); display: flex; align-items: center; gap: 6px; }
  .pie { display: flex; align-items: center; gap: 8px; margin-top: 14px; }
  .hueco { flex: 1; }
</style>
