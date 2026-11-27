<script>
  // Todos los comentarios del documento: ir a ellos, cambiar su texto, borrarlos.
  import { Highlighter, Underline, Strikethrough, StickyNote, Type, PenLine, Square, Trash2 } from "@lucide/svelte";
  import { invocar, cambiar, irA } from "../lib/pdf.svelte.js";
  import { t } from "../lib/i18n.svelte.js";

  let { p } = $props();
  const ICONOS = { resaltado: Highlighter, subrayado: Underline, tachado: Strikethrough, ondulado: Underline, nota: StickyNote, texto: Type, dibujo: PenLine, forma: Square };
  const NOMBRES = { resaltado: "Resaltado", subrayado: "Subrayado", tachado: "Tachado", ondulado: "Subrayado", nota: "Nota", texto: "Texto", dibujo: "Dibujo", forma: "Forma" };

  let lista = $state([]);
  let editando = $state(null);
  $effect(() => {
    p.version;
    p.revDoc;
    p.rev.reduce((a, b) => a + b, 0);
    invocar("comentarios", { id: p.id, p: null }).then((l) => (lista = l)).catch(() => (lista = []));
  });

  async function guardarTexto(c, texto) {
    editando = null;
    if (texto !== c.texto) await cambiar(p, "editar_comentario", { p: c.p, i: c.i, texto }, { pagina: c.p });
  }
</script>

<div class="lista">
  <div class="etiqueta tit">{t("Comentarios")} <span class="num">{lista.length || ""}</span></div>
  {#each lista as c (c.p + ":" + c.i)}
    {@const I = ICONOS[c.tipo] ?? Square}
    <div class="item" class:actual={c.p === p.vista.pagina}>
      <button type="button" class="cab" onclick={() => (p.vista.irA = { pagina: c.p, y: c.r[1], suave: true })}>
        <I size={13} strokeWidth={1.9} />
        <span class="tipo">{t(NOMBRES[c.tipo])}</span>
        <span class="pag num">{p.paginas[c.p]?.label}</span>
      </button>
      {#if editando === c}
        <!-- svelte-ignore a11y_autofocus -->
        <textarea autofocus rows="3" value={c.texto} onblur={(e) => guardarTexto(c, e.target.value)} onkeydown={(e) => e.key === "Escape" && (editando = null)}></textarea>
      {:else}
        <button type="button" class="texto" class:vacio={!c.texto} onclick={() => (editando = c)}>{c.texto || t("Añadir un comentario…")}</button>
      {/if}
      <button type="button" class="borrar ico" title={t("Borrar")} onclick={() => cambiar(p, "borrar_anotacion_i", { p: c.p, i: c.i }, { pagina: c.p })}><Trash2 size={13} strokeWidth={1.9} /></button>
    </div>
  {:else}
    <p class="vacio-l">{t("Este PDF no tiene comentarios.")}</p>
  {/each}
</div>

<style>
  .lista { flex: 1; overflow-y: auto; padding: 6px 8px 14px; }
  .tit { padding: 6px 8px; display: flex; gap: 6px; }
  .item { position: relative; padding: 6px 8px 8px; border-radius: 8px; margin-bottom: 4px; transition: background-color .15s; }
  .item:hover { background: var(--hov); }
  .item.actual { background: var(--chip); }
  .cab { display: flex; align-items: center; gap: 6px; width: 100%; border: 0; background: none; padding: 0; color: var(--ink2); font-size: var(--fs-meta); font-weight: 600; }
  .pag { margin-left: auto; color: var(--ink3); padding-right: 22px; }
  .texto { display: block; width: 100%; text-align: left; border: 0; background: none; padding: 4px 0 0; color: var(--ink); font-size: var(--fs-small); line-height: 1.35; white-space: pre-wrap; word-break: break-word; }
  .texto.vacio { color: var(--ink3); }
  textarea { width: 100%; margin-top: 4px; resize: vertical; border: 1px solid var(--line2); border-radius: 8px; background: var(--field); padding: 6px; font: 400 var(--fs-small)/1.35 var(--sans); outline: none; }
  .borrar { position: absolute; top: 2px; right: 2px; height: 24px; min-width: 24px; padding: 0; opacity: 0; }
  .item:hover .borrar { opacity: 1; }
  .vacio-l { color: var(--ink3); font-size: var(--fs-small); padding: 0 8px; }
</style>
