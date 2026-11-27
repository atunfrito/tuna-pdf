<script>
  // Barra lateral: miniaturas o marcadores, con el selector segmentado arriba.
  import { Images, BookMarked } from "@lucide/svelte";
  import Segmentado from "./Segmentado.svelte";
  import Miniaturas from "./Miniaturas.svelte";
  import Marcador from "./Marcador.svelte";
  import { ajustes, guardar } from "../lib/ajustes.svelte.js";
  import { t } from "../lib/i18n.svelte.js";

  let { p } = $props();
</script>

<aside>
  <div class="cab">
    <Segmentado
      opciones={[
        { valor: "miniaturas", icono: Images, titulo: t("Miniaturas") },
        { valor: "marcadores", icono: BookMarked, titulo: t("Marcadores") },
      ]}
      valor={ajustes.panel}
      onelegir={(v) => ((ajustes.panel = v), guardar())}
      ancho={64}
    />
  </div>
  {#if ajustes.panel === "marcadores"}
    <div class="arbol">
      <div class="etiqueta tit">{t("Marcadores")}</div>
      {#each p.marcadores as m}
        <Marcador {m} {p} />
      {:else}
        <p class="vacio">{t("Este PDF no tiene marcadores.")}</p>
      {/each}
    </div>
  {:else}
    <Miniaturas {p} />
  {/if}
</aside>

<style>
  aside { width: 188px; flex: none; display: flex; flex-direction: column; background: var(--side); border-right: 1px solid var(--line); min-height: 0; }
  :global(aside.ancho) { width: 260px; }
  .cab { padding: 10px 12px 6px; display: flex; justify-content: center; }
  .arbol { flex: 1; overflow-y: auto; padding: 6px 8px 14px; }
  .tit { padding: 6px 8px 6px; }
  .vacio { color: var(--ink3); font-size: var(--fs-small); padding: 0 8px; }
</style>
