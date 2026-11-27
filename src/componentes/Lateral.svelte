<script>
  // Barra lateral: miniaturas, marcadores, comentarios y archivo (capas y
  // adjuntos), con el selector segmentado arriba.
  import { Images, BookMarked, MessageSquare, Paperclip, BookmarkPlus } from "@lucide/svelte";
  import Segmentado from "./Segmentado.svelte";
  import Miniaturas from "./Miniaturas.svelte";
  import Marcador from "./Marcador.svelte";
  import PanelComentarios from "./PanelComentarios.svelte";
  import PanelArchivo from "./PanelArchivo.svelte";
  import { ajustes, guardar } from "../lib/ajustes.svelte.js";
  import { cambiar } from "../lib/pdf.svelte.js";
  import { t } from "../lib/i18n.svelte.js";

  let { p } = $props();

  // Marcadores: se edita una copia y se manda entera.
  const copia = () => JSON.parse(JSON.stringify(p.marcadores));
  function en(arbol, ruta) {
    let lista = arbol;
    for (const k of ruta.slice(0, -1)) lista = lista[k].h;
    return [lista, ruta.at(-1)];
  }
  const enviar = (lista) => cambiar(p, "poner_marcadores", { lista });
  function renombrar(ruta, titulo) {
    const a = copia();
    const [l, k] = en(a, ruta);
    l[k].t = titulo;
    enviar(a);
  }
  function borrar(ruta) {
    const a = copia();
    const [l, k] = en(a, ruta);
    l.splice(k, 1);
    enviar(a);
  }
  function anadir() {
    const a = copia();
    const pg = p.vista.pagina;
    // Se coloca en orden de página entre los de primer nivel.
    const k = a.findIndex((m) => m.p != null && m.p > pg);
    a.splice(k < 0 ? a.length : k, 0, { t: `${t("Página")} ${p.paginas[pg].label}`, p: pg, h: [] });
    enviar(a);
  }
</script>

<aside>
  <div class="cab">
    <Segmentado
      opciones={[
        { valor: "miniaturas", icono: Images, titulo: t("Miniaturas") },
        { valor: "marcadores", icono: BookMarked, titulo: t("Marcadores") },
        { valor: "comentarios", icono: MessageSquare, titulo: t("Comentarios") },
        { valor: "archivo", icono: Paperclip, titulo: t("Capas y adjuntos") },
      ]}
      valor={ajustes.panel}
      onelegir={(v) => ((ajustes.panel = v), guardar())}
      ancho={38}
    />
  </div>
  {#if ajustes.panel === "marcadores"}
    <div class="arbol">
      <div class="etiqueta tit">
        {t("Marcadores")}
        <button type="button" class="ico mas" title={t("Añadir marcador en esta página")} onclick={anadir}><BookmarkPlus size={14} strokeWidth={1.9} /></button>
      </div>
      {#each p.marcadores as m, k}
        <Marcador {m} {p} ruta={[k]} onrenombrar={renombrar} onborrar={borrar} />
      {:else}
        <p class="vacio">{t("Este PDF no tiene marcadores.")}</p>
      {/each}
    </div>
  {:else if ajustes.panel === "comentarios"}
    <PanelComentarios {p} />
  {:else if ajustes.panel === "archivo"}
    <PanelArchivo {p} />
  {:else}
    <Miniaturas {p} />
  {/if}
</aside>

<style>
  aside { width: 196px; flex: none; display: flex; flex-direction: column; background: var(--side); border-right: 1px solid var(--line); min-height: 0; }
  .cab { padding: 10px 12px 6px; display: flex; justify-content: center; }
  .arbol { flex: 1; overflow-y: auto; padding: 6px 8px 14px; }
  .tit { padding: 6px 8px; display: flex; align-items: center; justify-content: space-between; }
  .mas { height: 22px; min-width: 22px; padding: 0; }
  .vacio { color: var(--ink3); font-size: var(--fs-small); padding: 0 8px; }
</style>
