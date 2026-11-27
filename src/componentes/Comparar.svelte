<script>
  // Comparar dos versiones: páginas lado a lado y las palabras que cambian,
  // marcadas (quitadas a la izquierda, añadidas a la derecha).
  import { X, LoaderCircle, ArrowLeftRight } from "@lucide/svelte";
  import { invocar, urlPagina, avisar } from "../lib/pdf.svelte.js";
  import { t } from "../lib/i18n.svelte.js";

  let { p, ruta, oncerrar } = $props();
  const dpr = window.devicePixelRatio || 1;

  let otro = $state(null);
  let ancho = $state(800);
  let difs = $state([]); // por página: { a: rects, b: rects, n }
  let hechas = $state(0);
  let cerrado = false;

  const nombreB = ruta.split(/[\\/]/).pop();
  const n = $derived(otro ? Math.max(p.paginas.length, otro.paginas.length) : 0);
  const anchoPag = $derived(Math.max(200, (ancho - 80) / 2));
  const conCambios = $derived(difs.filter((d) => d?.n).length);

  $effect(() => {
    (async () => {
      try {
        const r = await invocar("abrir", { ruta, clave: null });
        otro = { ...r, rev: r.paginas.map(() => 0), revDoc: 0 };
        for (let i = 0; i < Math.max(p.paginas.length, r.paginas.length) && !cerrado; i++) {
          difs[i] = await comparar(i);
          hechas = i + 1;
        }
      } catch (e) {
        avisar(String(e) === "CLAVE" ? t("Este PDF tiene contraseña") : String(e), "err");
        oncerrar();
      }
    })();
    return () => {
      cerrado = true;
      if (otro) invocar("cerrar", { id: otro.id });
    };
  });

  // Palabras de una página: texto y caja unida de sus caracteres.
  function palabras(tx) {
    const out = [];
    let cur = null;
    tx.t.forEach((c, i) => {
      const r = tx.r.slice(i * 4, i * 4 + 4);
      if (/\s/.test(c) || r[2] <= r[0]) {
        cur = null;
        return;
      }
      if (!cur) out.push((cur = { w: "", r: [...r] }));
      cur.w += c;
      cur.r = [Math.min(cur.r[0], r[0]), Math.min(cur.r[1], r[1]), Math.max(cur.r[2], r[2]), Math.max(cur.r[3], r[3])];
    });
    return out;
  }
  const texto = (id, i, max) => (i < max ? invocar("texto", { id, p: i }).then((x) => palabras({ t: [...x.t], r: x.r })) : Promise.resolve([]));

  // Diferencia por palabras (subsecuencia común más larga).
  async function comparar(i) {
    const [a, b] = await Promise.all([texto(p.id, i, p.paginas.length), texto(otro.id, i, otro.paginas.length)]);
    if (a.length * b.length > 4e6) {
      const sa = new Set(a.map((x) => x.w)), sb = new Set(b.map((x) => x.w));
      const ra = a.filter((x) => !sb.has(x.w)).map((x) => x.r), rb = b.filter((x) => !sa.has(x.w)).map((x) => x.r);
      return { a: ra, b: rb, n: ra.length + rb.length };
    }
    const m = a.length, k = b.length;
    const L = Array.from({ length: m + 1 }, () => new Uint32Array(k + 1));
    for (let x = m - 1; x >= 0; x--) for (let y = k - 1; y >= 0; y--) L[x][y] = a[x].w === b[y].w ? L[x + 1][y + 1] + 1 : Math.max(L[x + 1][y], L[x][y + 1]);
    const ra = [], rb = [];
    let x = 0, y = 0;
    while (x < m && y < k) {
      if (a[x].w === b[y].w) (x++, y++);
      else if (L[x + 1][y] >= L[x][y + 1]) ra.push(a[x++].r);
      else rb.push(b[y++].r);
    }
    while (x < m) ra.push(a[x++].r);
    while (y < k) rb.push(b[y++].r);
    return { a: ra, b: rb, n: ra.length + rb.length };
  }
</script>

<div class="comparar mesa">
  <div class="cab">
    <ArrowLeftRight size={16} strokeWidth={1.75} />
    <span class="doc">{p.nombre}</span>
    <span class="vs">↔</span>
    <span class="doc">{nombreB}</span>
    <span class="estado num">
      {#if otro && hechas < n}<LoaderCircle size={13} class="gira" /> {hechas} / {n}{:else if otro}{conCambios ? t("{n} páginas con cambios", { n: conCambios }) : t("Sin cambios en el texto")}{/if}
    </span>
    <button type="button" class="ico" title={t("Cerrar")} onclick={oncerrar}><X size={16} strokeWidth={1.75} /></button>
  </div>
  <div class="filas" bind:clientWidth={ancho}>
    {#if otro}
      {#each { length: n } as _, i}
        <div class="fila" class:cambio={difs[i]?.n}>
          <span class="num etq">{i + 1}{#if difs[i]?.n} · {difs[i].n}{/if}</span>
          {#each [[p, "a"], [otro, "b"]] as [d, lado]}
            {@const pg = d.paginas[i]}
            {#if pg}
              {@const k = anchoPag / pg.w}
              <div class="hoja" style="width:{anchoPag}px; height:{pg.h * k}px">
                <img src={urlPagina(d, i, (anchoPag * dpr) / pg.w)} alt="" loading="lazy" draggable="false" />
                {#each difs[i]?.[lado] ?? [] as r}
                  <span class="dif {lado}" style="left:{r[0] * k - 1}px; top:{r[1] * k - 1}px; width:{(r[2] - r[0]) * k + 2}px; height:{(r[3] - r[1]) * k + 2}px"></span>
                {/each}
              </div>
            {:else}
              <div class="hoja vacia" style="width:{anchoPag}px"></div>
            {/if}
          {/each}
        </div>
      {/each}
    {/if}
  </div>
</div>

<style>
  .comparar { position: absolute; inset: 0; z-index: 12; display: flex; flex-direction: column; }
  .cab { height: 44px; flex: none; display: flex; align-items: center; gap: 10px; padding: 0 12px 0 16px; background: var(--win); border-bottom: 1px solid var(--line); font-size: var(--fs-small); }
  .doc { font-weight: 600; max-width: 30%; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .vs { color: var(--ink3); }
  .estado { margin-left: auto; color: var(--ink2); display: flex; align-items: center; gap: 6px; }
  .filas { flex: 1; overflow-y: auto; padding: 20px 24px 40px; display: flex; flex-direction: column; gap: 22px; }
  .fila { display: flex; gap: 16px; justify-content: center; position: relative; padding-top: 18px; }
  .etq { position: absolute; top: 0; left: 50%; translate: -50% 0; font-size: var(--fs-meta); color: var(--ink3); }
  .cambio .etq { color: var(--red); font-weight: 600; }
  .hoja { position: relative; background: #fff; box-shadow: var(--hoja); border-radius: 2px; overflow: hidden; flex: none; }
  .hoja.vacia { background: transparent; box-shadow: inset 0 0 0 1px var(--line2); }
  .hoja img { width: 100%; height: 100%; display: block; }
  .dif { position: absolute; border-radius: 2px; mix-blend-mode: multiply; }
  .dif.a { background: rgba(200, 16, 46, 0.28); }
  .dif.b { background: rgba(47, 122, 76, 0.32); }
</style>
