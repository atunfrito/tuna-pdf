<script>
  // Organizar páginas: todas a la vista como cartas sobre la mesa. Se eligen
  // (clic, Ctrl clic, Shift clic) y se giran, borran, mueven (arrastrando),
  // se insertan en blanco o de otro PDF, o se sacan a un PDF nuevo.
  import { RotateCcw, RotateCw, Trash2, FilePlus2, FileInput, FileOutput, X, ListOrdered } from "@lucide/svelte";
  import Segmentado from "./Segmentado.svelte";
  import { doc, opPaginas, urlPagina, invocar, avisar, irA, cambiar } from "../lib/pdf.svelte.js";
  import { ajustes } from "../lib/ajustes.svelte.js";
  import { t } from "../lib/i18n.svelte.js";

  let { p } = $props();
  const ANCHO = 150;
  const dpr = window.devicePixelRatio || 1;

  let sel = $state(new Set([p.vista.pagina]));
  let ultimo = p.vista.pagina;
  let arrastrando = $state(null); // índice que se arrastra
  let destino = $state(null); // hueco donde caería (0..n)
  const n = $derived(p.paginas.length);
  const lista = $derived([...sel].filter((i) => i < n).sort((a, b) => a - b));

  function clic(e, i) {
    if (e.shiftKey) {
      const [a, b] = [Math.min(ultimo, i), Math.max(ultimo, i)];
      sel = new Set(Array.from({ length: b - a + 1 }, (_, k) => a + k));
    } else if (e.ctrlKey) {
      const s = new Set(sel);
      s.has(i) ? s.delete(i) : s.add(i);
      sel = s;
      ultimo = i;
    } else {
      sel = new Set([i]);
      ultimo = i;
    }
  }

  const op = async (o) => {
    if (await opPaginas(p, o)) return true;
  };
  const girar = (g) => op({ k: "girar", paginas: lista, grados: g });
  async function borrar() {
    if (lista.length && (await op({ k: "borrar", paginas: lista }))) sel = new Set([Math.min(lista[0], p.paginas.length - 1)]);
  }
  async function blanca() {
    const en = (lista.at(-1) ?? n - 1) + 1;
    if (await op({ k: "blanca", en })) sel = new Set([en]);
  }
  async function insertar() {
    const { open } = await import("@tauri-apps/plugin-dialog");
    const ruta = await open({ filters: [{ name: "PDF", extensions: ["pdf"] }] });
    if (ruta) await op({ k: "insertar", ruta, en: (lista.at(-1) ?? n - 1) + 1 });
  }
  async function extraer() {
    const { save } = await import("@tauri-apps/plugin-dialog");
    const ruta = await save({ defaultPath: p.ruta.replace(/\.pdf$/i, ` (${lista.map((i) => i + 1).join(",").slice(0, 30)}).pdf`), filters: [{ name: "PDF", extensions: ["pdf"] }] });
    if (!ruta) return;
    try {
      await invocar("extraer", { id: p.id, paginas: lista, ruta });
      avisar(t("Guardado"), "ok", ruta.split(/[\\/]/).pop());
    } catch (e) {
      avisar(String(e), "err");
    }
  }

  // Arrastrar para mover: las elegidas (o la arrastrada) van al hueco de destino.
  function soltar() {
    const mover = sel.has(arrastrando) ? lista : [arrastrando];
    const resto = Array.from({ length: n }, (_, i) => i).filter((i) => !mover.includes(i));
    const antes = Array.from({ length: destino }, (_, i) => i).filter((i) => !mover.includes(i)).length;
    const orden = [...resto.slice(0, antes), ...mover, ...resto.slice(antes)];
    arrastrando = destino = null;
    if (orden.every((v, i) => v === i)) return;
    op({ k: "orden", orden }).then((ok) => ok && (sel = new Set(mover.map((_, k) => antes + k))));
  }
  function sobre(e, i) {
    if (arrastrando == null) return;
    e.preventDefault();
    const r = e.currentTarget.getBoundingClientRect();
    destino = e.clientX < r.left + r.width / 2 ? i : i + 1;
  }

  // Numeración (etiquetas de página) desde la primera elegida.
  let numerar = $state(false);
  let num = $state({ estilo: "D", prefijo: "", inicio: 1 });
  async function aplicarNumeracion() {
    numerar = false;
    await cambiar(p, "poner_etiquetas", { desde: lista[0] ?? 0, estilo: num.estilo, prefijo: num.prefijo, inicio: Number(num.inicio) || 1 });
  }

  function teclas(e) {
    if (e.target.closest("input, textarea")) return;
    if (e.key === "Delete") borrar();
    else if (e.key === "Escape") doc.organizar = false;
    else if (e.ctrlKey && e.key.toLowerCase() === "a") {
      e.preventDefault();
      sel = new Set(Array.from({ length: n }, (_, i) => i));
    }
  }
</script>

<svelte:window onkeydown={teclas} />

<div class="organizar mesa" data-fondo={ajustes.fondo}>
  <div class="rejilla">
    {#each p.paginas as pg, i (p.revDoc + ":" + i)}
      {@const alto = Math.round((pg.h / pg.w) * ANCHO)}
      <div
        class="carta"
        class:elegida={sel.has(i)}
        class:antes={destino === i}
        class:despues={destino === i + 1 && i === n - 1}
        draggable="true"
        ondragstart={(e) => ((arrastrando = i), e.dataTransfer.setData("text/plain", String(i)))}
        ondragover={(e) => sobre(e, i)}
        ondrop={(e) => (e.preventDefault(), soltar())}
        ondragend={() => (arrastrando = destino = null)}
        onclick={(e) => clic(e, i)}
        ondblclick={() => ((doc.organizar = false), irA(i))}
        role="button"
        tabindex="0"
        onkeydown={() => {}}
      >
        <span class="img" style="height:{alto}px; width:{ANCHO}px">
          <img src={urlPagina(p, i, (ANCHO * dpr) / pg.w)} alt="" draggable="false" loading="lazy" />
        </span>
        <span class="num">{pg.label}</span>
      </div>
    {/each}
  </div>

  <div class="barra">
    <span class="cuenta"><span class="n num">{lista.length}</span><span>{lista.length === 1 ? t("seleccionada") : t("seleccionadas")}</span></span>
    <span class="sep"></span>
    <button type="button" title={t("Girar a la izquierda")} onclick={() => girar(-90)} disabled={!lista.length}><RotateCcw size={15} strokeWidth={1.9} /></button>
    <button type="button" title={t("Girar a la derecha")} onclick={() => girar(90)} disabled={!lista.length}><RotateCw size={15} strokeWidth={1.9} /></button>
    <button type="button" title={t("Eliminar (Supr)")} onclick={borrar} disabled={!lista.length || lista.length >= n}><Trash2 size={15} strokeWidth={1.9} /></button>
    <span class="sep"></span>
    <button type="button" onclick={blanca} title={t("Página en blanco")}><FilePlus2 size={15} strokeWidth={1.9} /><span class="txt">{t("Página en blanco")}</span></button>
    <button type="button" onclick={insertar} title={t("Insertar PDF")}><FileInput size={15} strokeWidth={1.9} /><span class="txt">{t("Insertar PDF")}</span></button>
    <button type="button" onclick={extraer} disabled={!lista.length} title={t("Extraer a un PDF nuevo")}><FileOutput size={15} strokeWidth={1.9} /><span class="txt">{t("Extraer a un PDF nuevo")}</span></button>
    <span class="pop">
      <button type="button" onclick={() => (numerar = !numerar)} disabled={!lista.length} title={t("Numeración")}><ListOrdered size={15} strokeWidth={1.9} /><span class="txt">{t("Numeración")}</span></button>
      {#if numerar}
        <div class="menu flotante">
          <span class="tit">{t("Desde la página {n}", { n: (lista[0] ?? 0) + 1 })}</span>
          <Segmentado
            opciones={[{ valor: "D", etiqueta: "1" }, { valor: "r", etiqueta: "i" }, { valor: "R", etiqueta: "I" }, { valor: "a", etiqueta: "a" }, { valor: "A", etiqueta: "A" }, { valor: "", etiqueta: "—" }]}
            valor={num.estilo}
            onelegir={(v) => (num.estilo = v)}
            ancho={30}
          />
          <label><span>{t("Prefijo")}</span><input class="campo" bind:value={num.prefijo} placeholder="A-" /></label>
          <label><span>{t("Empieza en")}</span><input class="campo num" type="number" min="1" bind:value={num.inicio} /></label>
          <button type="button" class="principal" onclick={aplicarNumeracion}>{t("Aplicar")}</button>
        </div>
      {/if}
    </span>
    <span class="sep"></span>
    <button type="button" class="principal" onclick={() => (doc.organizar = false)}>{t("Hecho")}</button>
    <button type="button" class="limpiar" aria-label={t("Cerrar")} onclick={() => (doc.organizar = false)}><X size={15} strokeWidth={1.9} /></button>
  </div>
</div>

<style>
  .organizar { flex: 1; min-width: 0; position: relative; overflow-y: auto; overflow-x: hidden; container-type: inline-size; }
  /* Si no cabe la barra, los botones se quedan solo con su icono (el texto sale al pasar el ratón). */
  @container (max-width: 1060px) { .barra .txt { display: none; } .barra button { padding: 0 9px; } }
  .rejilla { display: flex; flex-wrap: wrap; gap: 26px 22px; padding: 28px 32px 110px; align-items: flex-end; }
  .carta { display: flex; flex-direction: column; align-items: center; gap: 7px; position: relative; border-radius: 6px; outline: none; }
  .img { display: block; background: #fff; border-radius: 3px; overflow: hidden; box-shadow: var(--hoja); transition: box-shadow .15s, transform .15s; }
  .img img { width: 100%; height: 100%; display: block; }
  .carta:hover .img { transform: translateY(-2px); }
  .elegida .img { box-shadow: 0 0 0 2px var(--ink), var(--hoja); }
  .num { font-size: var(--fs-meta); color: var(--ink3); padding: 0 7px; border-radius: 8px; line-height: 16px; }
  .elegida .num { background: var(--ink); color: var(--win); font-weight: 600; }
  .antes::before, .despues::after {
    content: ""; position: absolute; top: 0; bottom: 22px; width: 3px; border-radius: 2px; background: var(--ink);
  }
  .antes::before { left: -13px; }
  .despues::after { right: -13px; }

  /* La barra flotante de selección de tuna-fonts. */
  .barra {
    position: sticky; bottom: 20px; margin: 0 auto; width: max-content; z-index: 6;
    display: flex; align-items: center; gap: 2px; padding: 5px; border-radius: 14px; background: var(--win); color: var(--ink);
    box-shadow: 0 14px 34px rgba(0, 0, 0, 0.16), 0 0 0 1px var(--line2); animation: tf-up .22s cubic-bezier(.2, .9, .3, 1); white-space: nowrap;
  }
  .cuenta { display: flex; align-items: center; gap: 8px; height: 32px; padding: 0 12px 0 8px; border-radius: 9px; background: var(--chip); font: 600 var(--fs-small) var(--sans); }
  .n { min-width: 20px; height: 20px; padding: 0 5px; border-radius: 999px; background: var(--red); color: #fff; font: 700 var(--fs-small) var(--sans); display: flex; align-items: center; justify-content: center; }
  .barra button {
    height: 32px; padding: 0 11px 0 9px; border: 0; border-radius: 9px; background: transparent; color: var(--ink);
    font: 600 var(--fs-small) var(--sans); display: flex; align-items: center; gap: 7px; transition: background-color .12s;
  }
  .barra button:hover:not(:disabled) { background: var(--hov); }
  .barra button:disabled { opacity: .35; cursor: default; }
  .barra .principal, .barra .principal:hover:not(:disabled) { background: var(--ink); color: var(--win); padding: 0 13px; }
  .pop { position: relative; display: flex; }
  .menu { position: absolute; bottom: 44px; left: 0; z-index: 8; width: 240px; padding: 12px; display: flex; flex-direction: column; gap: 10px; }
  .menu .tit { font: 600 var(--fs-meta) var(--sans); letter-spacing: .08em; text-transform: uppercase; color: var(--ink3); }
  .menu label { display: flex; align-items: center; justify-content: space-between; gap: 8px; font-size: var(--fs-small); color: var(--ink2); }
  .menu label input { width: 110px; }
  .menu .principal { justify-content: center; }
  .limpiar { width: 32px; padding: 0 !important; justify-content: center; color: var(--ink3) !important; }
</style>
