<script>
  // Aviso de versión nueva, abajo a la izquierda. «Ahora no» lo cierra hasta la
  // próxima vez que se abra la app.
  import { ArrowDownToLine } from "@lucide/svelte";
  import { nueva, instalarApp } from "../lib/actualizador.svelte.js";
  import { t } from "../lib/i18n.svelte.js";

  const pct = $derived(nueva.total > 0 ? Math.min(100, Math.round((nueva.bajado / nueva.total) * 100)) : 0);
  const ocupado = $derived(nueva.estado === "bajando" || nueva.estado === "instalando");
  const ver = $derived(!nueva.cerrado && (nueva.estado === "disponible" || ocupado || (nueva.estado === "error" && nueva.version)));
  // El plugin dice "signature" si el paquete no está firmado con nuestra clave.
  const firmaMala = $derived(/signature/i.test(nueva.error));
</script>

{#if ver}
  <div class="act" role="status">
    <span class="flecha"><ArrowDownToLine size={14} strokeWidth={2} /></span>
    <div class="txt">
      <b>{t("tuna-pdf {v} disponible", { v: nueva.version })}</b>
      <span>
        {#if nueva.estado === "instalando"}{t("Instalando…")}
        {:else if nueva.estado === "bajando"}{t("Bajando… {pct} %", { pct })}
        {:else if nueva.estado === "error"}{firmaMala ? t("La firma no cuadra: no se ha instalado nada.") : t("No se ha podido actualizar.")}
        {:else if nueva.sinGuardar}{t("Guarda antes tus cambios: la app se cierra para actualizarse.")}
        {:else if nueva.portable}{t("Esta es la portable: bájala de la página de la versión.")}
        {:else}{t("Se instala en un momento y la app se vuelve a abrir.")}{/if}
      </span>
    </div>
    {#if ocupado}
      <span class="barra"><span style:width="{nueva.total ? pct : 100}%" class:sin={!nueva.total}></span></span>
    {:else}
      <div class="botones">
        <button type="button" class="no" onclick={() => (nueva.cerrado = true)}>{t("Ahora no")}</button>
        <button type="button" class="si" onclick={instalarApp}>{nueva.portable ? t("Descargar") : nueva.estado === "error" ? t("Reintentar") : t("Actualizar")}</button>
      </div>
    {/if}
  </div>
{/if}

<style>
  .act {
    position: absolute; left: 14px; bottom: 14px; z-index: 30; width: 262px; overflow: hidden;
    display: grid; grid-template-columns: 18px minmax(0, 1fr); gap: 8px; padding: 12px;
    border-radius: 10px; background: var(--win); box-shadow: 0 10px 28px rgba(0, 0, 0, 0.16), 0 0 0 1px var(--line2); animation: tf-up 0.25s ease-out;
  }
  .flecha { color: var(--ink2); display: flex; padding-top: 1px; }
  .txt { display: flex; flex-direction: column; gap: 2px; font-size: var(--fs-small); line-height: 1.4; }
  .txt b { font-weight: 600; }
  .txt span { color: var(--ink2); }
  .botones { grid-column: 1 / -1; display: flex; justify-content: flex-end; gap: 4px; }
  button { height: 26px; padding: 0 11px; border-radius: 999px; border: 0; font: 600 var(--fs-small) var(--sans); transition: background-color 0.15s, color 0.15s; }
  .no { background: transparent; color: var(--ink2); }
  .no:hover { background: var(--hov); color: var(--ink); }
  .si { background: var(--ink); color: var(--win); }
  .barra { grid-column: 1 / -1; height: 2px; background: var(--line); border-radius: 2px; overflow: hidden; }
  .barra span { display: block; height: 100%; background: var(--ink); transition: width 0.25s linear; }
  .barra span.sin { animation: late 1.2s ease-in-out infinite; }
  @keyframes late { 50% { opacity: 0.35; } }
</style>
