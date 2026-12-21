<script>
  // Pedir la contraseña de un PDF protegido.
  import { X, Lock } from "@lucide/svelte";
  import { doc, abrir } from "../lib/pdf.svelte.js";
  import { t } from "../lib/i18n.svelte.js";

  let { oncerrar } = $props();
  let clave = $state("");
  const cancelar = () => ((doc.pideClave = null), oncerrar());
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && cancelar()} />

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="velo" onclick={cancelar} onkeydown={(e) => e.key === "Escape" && cancelar()}>
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
  <form class="modal caja" aria-label="clave" onclick={(e) => e.stopPropagation()} onsubmit={(e) => (e.preventDefault(), abrir(doc.pideClave.ruta, clave))}>
    <div class="cab">
      <h2>{t("Este PDF tiene contraseña")}</h2>
      <button type="button" class="cerrar" aria-label={t("Cerrar")} onclick={cancelar}><X size={13} strokeWidth={2} /></button>
    </div>
    <p class="pista nombre">{doc.pideClave.ruta.split(/[\\/]/).pop()}</p>
    <!-- svelte-ignore a11y_autofocus -->
    <input class="campo" type="password" bind:value={clave} placeholder={t("Contraseña")} autofocus />
    {#if doc.pideClave.mal}<p class="error">{t("Contraseña incorrecta")}</p>{/if}
    <div class="pie">
      <button type="button" class="boton" onclick={cancelar}>{t("Cancelar")}</button>
      <button type="submit" class="boton principal" disabled={!clave}><Lock size={13} strokeWidth={2} />{t("Abrir")}</button>
    </div>
  </form>
</div>

<style>
  .caja { width: 400px; padding: 16px 16px 18px 24px; display: flex; flex-direction: column; gap: 12px; }
  .nombre { margin: -4px 0 0; font-family: var(--mono); word-break: break-all; }
  .error { margin: 0; color: var(--red); font-size: var(--fs-small); }
  .pie { display: flex; gap: 8px; justify-content: flex-end; margin-top: 4px; }
</style>
