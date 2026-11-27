<script>
  // Ctrl K: buscar cualquier acción y lanzarla con Enter. También «ir a la página N».
  import { Search } from "@lucide/svelte";
  import { t } from "../lib/i18n.svelte.js";

  let { acciones, oncerrar } = $props();
  let q = $state("");
  let k = $state(0);
  let campo;

  const quitarTildes = (s) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
  const lista = $derived.by(() => {
    const b = quitarTildes(q.trim());
    const out = acciones.filter((a) => !a.oculta && (!b || quitarTildes(a.nombre).includes(b)));
    const n = /^\d+$/.test(q.trim()) ? Number(q.trim()) : null;
    const ir = acciones.find((a) => a.id === "ir");
    if (n && ir) out.unshift({ ...ir, nombre: `${ir.nombre} ${n}`, hacer: () => ir.hacer(n) });
    return out;
  });
  $effect(() => {
    q;
    k = 0;
  });
  $effect(() => campo?.focus());

  function lanzar(a) {
    oncerrar();
    a?.hacer();
  }
  function teclas(e) {
    if (e.key === "ArrowDown") (e.preventDefault(), (k = Math.min(lista.length - 1, k + 1)));
    else if (e.key === "ArrowUp") (e.preventDefault(), (k = Math.max(0, k - 1)));
    else if (e.key === "Enter") lanzar(lista[k]);
    else if (e.key === "Escape") oncerrar();
  }
</script>

<div class="velo arriba" onclick={(e) => e.target === e.currentTarget && oncerrar()} role="presentation">
  <div class="paleta modal">
    <label class="buscar">
      <Search size={16} strokeWidth={1.9} />
      <input bind:this={campo} bind:value={q} onkeydown={teclas} placeholder={t("Buscar una acción…")} spellcheck="false" />
    </label>
    <div class="lista">
      {#each lista as a, i}
        <button type="button" class="op" class:marcada={i === k} onmousemove={() => (k = i)} onclick={() => lanzar(a)}>
          {#if a.icono}<a.icono size={15} strokeWidth={1.75} />{/if}
          <span class="txt">{a.nombre}</span>
          {#if a.atajo}<kbd>{a.atajo}</kbd>{/if}
        </button>
      {/each}
    </div>
  </div>
</div>

<style>
  .arriba { place-items: start center; padding-top: 12vh; }
  .paleta { width: 520px; max-width: calc(100vw - 32px); padding: 6px; }
  .buscar { display: flex; align-items: center; gap: 10px; padding: 0 10px; height: 44px; color: var(--ink3); border-bottom: 1px solid var(--line); margin-bottom: 5px; }
  input { flex: 1; border: 0; background: transparent; outline: none; font-size: var(--fs-lead); color: var(--ink); }
  .lista { max-height: 360px; overflow-y: auto; display: flex; flex-direction: column; }
  .op { height: 34px; color: var(--ink2); }
  .op.marcada { color: var(--ink); }
</style>
