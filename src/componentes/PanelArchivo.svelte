<script>
  // Capas (mostrar u ocultar) y archivos adjuntos (guardar, añadir, quitar).
  import { Paperclip, Download, Plus, Trash2, Eye, EyeOff } from "@lucide/svelte";
  import { invocar, cambiar, pedirGuardar, tamTexto, avisar } from "../lib/pdf.svelte.js";
  import { t } from "../lib/i18n.svelte.js";

  let { p } = $props();
  let capas = $state([]);
  let adjuntos = $state([]);

  $effect(() => {
    p.version;
    p.revDoc;
    invocar("capas", { id: p.id }).then((l) => (capas = l)).catch(() => (capas = []));
    invocar("adjuntos", { id: p.id }).then((l) => (adjuntos = l)).catch(() => (adjuntos = []));
  });

  function alternarCapa(c) {
    const ocultas = capas.filter((x) => (x === c ? x.visible : !x.visible)).map((x) => x.id);
    cambiar(p, "poner_capas", { ocultas });
  }
  async function guardarAdjunto(i, nombre) {
    const ext = nombre.includes(".") ? nombre.split(".").pop() : "*";
    const ruta = await pedirGuardar(nombre, ext, ext.toUpperCase());
    if (!ruta) return;
    try {
      await invocar("guardar_adjunto", { id: p.id, i, ruta });
      avisar(t("Guardado"), "ok", ruta.split(/[\\/]/).pop());
    } catch (e) {
      avisar(String(e), "err");
    }
  }
  async function anadir() {
    const { open } = await import("@tauri-apps/plugin-dialog");
    const ruta = await open({});
    if (ruta) cambiar(p, "anadir_adjunto", { ruta });
  }
</script>

<div class="lista">
  <div class="etiqueta tit">{t("Capas")}</div>
  {#each capas as c (c.id.join(":"))}
    <button type="button" class="fila" class:oculta={!c.visible} onclick={() => alternarCapa(c)}>
      {#if c.visible}<Eye size={14} strokeWidth={1.8} />{:else}<EyeOff size={14} strokeWidth={1.8} />{/if}
      <span class="txt">{c.nombre || "—"}</span>
    </button>
  {:else}
    <p class="vacio">{t("Este PDF no tiene capas.")}</p>
  {/each}

  <div class="etiqueta tit dos">
    {t("Adjuntos")}
    <button type="button" class="ico mas" title={t("Adjuntar un archivo")} onclick={anadir}><Plus size={14} strokeWidth={2} /></button>
  </div>
  {#each adjuntos as [nombre, tam], i (nombre + i)}
    <div class="fila adj">
      <Paperclip size={14} strokeWidth={1.8} />
      <span class="txt" title={nombre}>{nombre}</span>
      <span class="tam num">{tamTexto(tam)}</span>
      <button type="button" class="ico mini" title={t("Guardar")} onclick={() => guardarAdjunto(i, nombre)}><Download size={13} strokeWidth={1.9} /></button>
      <button type="button" class="ico mini" title={t("Borrar")} onclick={() => cambiar(p, "borrar_adjunto", { i })}><Trash2 size={13} strokeWidth={1.9} /></button>
    </div>
  {:else}
    <p class="vacio">{t("Este PDF no tiene adjuntos.")}</p>
  {/each}
</div>

<style>
  .lista { flex: 1; overflow-y: auto; padding: 6px 8px 14px; }
  .tit { padding: 6px 8px; display: flex; align-items: center; justify-content: space-between; }
  .dos { margin-top: 14px; }
  .mas { height: 22px; min-width: 22px; padding: 0; }
  .fila { display: flex; align-items: center; gap: 8px; width: 100%; min-height: 28px; padding: 0 8px; border: 0; border-radius: 6px; background: none; color: var(--ink); font-size: var(--fs-small); text-align: left; }
  .fila:hover { background: var(--hov); }
  .fila.oculta { color: var(--ink3); }
  .txt { flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .tam { color: var(--ink3); font-size: var(--fs-meta); }
  .mini { height: 22px; min-width: 22px; padding: 0; opacity: 0; }
  .adj:hover .mini { opacity: 1; }
  .vacio { color: var(--ink3); font-size: var(--fs-small); padding: 0 8px; margin: 4px 0; }
</style>
