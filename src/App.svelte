<script>
  import { FolderOpen, PanelLeft, Minus, Plus, MoveHorizontal, Maximize, Sun, Moon, X, ChevronLeft, ChevronRight, LoaderCircle } from "@lucide/svelte";
  import Controles from "./componentes/Controles.svelte";
  import Visor from "./componentes/Visor.svelte";
  import Miniaturas from "./componentes/Miniaturas.svelte";
  import { ajustes, cargarAjustes, guardar, cambiarTema, enTauri } from "./lib/ajustes.svelte.js";
  import { doc, vista, abrir, pedirArchivo, cerrar, irA, zoomPaso, ponerZoom } from "./lib/pdf.svelte.js";

  let arrastrando = $state(false);
  let campoPagina = $state("");
  const n = $derived(doc.actual?.paginas.length ?? 0);
  const etiqueta = $derived(doc.actual?.paginas[vista.pagina]?.label ?? "");

  $effect(() => {
    campoPagina = etiqueta;
  });

  $effect(() => {
    document.title = doc.actual ? `${doc.actual.nombre} · tuna-read` : "tuna-read";
  });

  // Arranque: ajustes, el PDF de la línea de órdenes y el arrastre de archivos.
  $effect(() => {
    cargarAjustes();
    if (!enTauri) return;
    let quitar = [];
    (async () => {
      const { invoke } = await import("@tauri-apps/api/core");
      const { listen } = await import("@tauri-apps/api/event");
      const { getCurrentWebview } = await import("@tauri-apps/api/webview");
      const inicial = await invoke("archivo_inicial");
      if (inicial) abrir(inicial);
      quitar.push(await listen("abrir-archivo", (e) => abrir(e.payload)));
      quitar.push(
        await getCurrentWebview().onDragDropEvent((e) => {
          const t = e.payload.type;
          if (t === "enter" || t === "over") arrastrando = true;
          else arrastrando = false;
          if (t === "drop") {
            const pdf = e.payload.paths.find((p) => p.toLowerCase().endsWith(".pdf"));
            if (pdf) abrir(pdf);
          }
        }),
      );
    })();
    return () => quitar.forEach((q) => q());
  });

  function irAEtiqueta() {
    const v = campoPagina.trim();
    const paginas = doc.actual.paginas;
    let i = paginas.findIndex((p) => p.label === v);
    if (i < 0 && /^\d+$/.test(v)) i = Number(v) - 1;
    if (i >= 0) irA(i);
    else campoPagina = etiqueta;
  }

  function teclas(e) {
    const en = e.target.closest("input, textarea");
    const k = e.key;
    if (e.ctrlKey && k.toLowerCase() === "o") return e.preventDefault(), pedirArchivo();
    if (k === "F4") return e.preventDefault(), alternarLateral();
    if (!doc.actual) return;
    if (e.ctrlKey && k.toLowerCase() === "w") return e.preventDefault(), cerrar();
    if (e.ctrlKey && (k === "+" || k === "=")) return e.preventDefault(), zoomPaso(1);
    if (e.ctrlKey && k === "-") return e.preventDefault(), zoomPaso(-1);
    if (e.ctrlKey && k === "0") return e.preventDefault(), (vista.ajuste = "ancho");
    if (e.ctrlKey && k === "1") return e.preventDefault(), ponerZoom(1);
    if (en) return;
    if (k === "ArrowRight" || (k === "PageDown" && vista.ajuste === "pagina")) return e.preventDefault(), irA(vista.pagina + 1);
    if (k === "ArrowLeft" || (k === "PageUp" && vista.ajuste === "pagina")) return e.preventDefault(), irA(vista.pagina - 1);
    if (k === "Home" && e.ctrlKey) return e.preventDefault(), irA(0);
    if (k === "End" && e.ctrlKey) return e.preventDefault(), irA(n - 1);
  }

  function alternarLateral() {
    ajustes.lateral = !ajustes.lateral;
    guardar();
  }
</script>

<svelte:window onkeydown={teclas} />

<div class="app grano">
  <header data-tauri-drag-region>
    <span class="marca logo" data-tauri-drag-region>tuna-read<i>.</i></span>
    <div class="grupo">
      <button type="button" class="ico" class:activo={ajustes.lateral && doc.actual} title="Panel lateral (F4)" onclick={alternarLateral} disabled={!doc.actual}>
        <PanelLeft size={17} strokeWidth={1.7} />
      </button>
      <button type="button" class="ico" title="Abrir PDF (Ctrl O)" onclick={pedirArchivo}>
        <FolderOpen size={17} strokeWidth={1.7} />
      </button>
    </div>

    <div class="titulo" data-tauri-drag-region>
      {#if doc.actual}
        <span class="nombre" title={doc.actual.ruta}>{doc.actual.titulo ?? doc.actual.nombre}</span>
        <button type="button" class="ico cerrar" title="Cerrar documento (Ctrl W)" onclick={cerrar}><X size={14} strokeWidth={2} /></button>
      {/if}
    </div>

    {#if doc.actual}
      <div class="grupo">
        <button type="button" class="ico" title="Página anterior (←)" onclick={() => irA(vista.pagina - 1)} disabled={vista.pagina === 0}>
          <ChevronLeft size={17} strokeWidth={1.7} />
        </button>
        <span class="paginas num">
          <input
            bind:value={campoPagina}
            onkeydown={(e) => e.key === "Enter" && (irAEtiqueta(), e.target.blur())}
            onblur={() => (campoPagina = etiqueta)}
            onfocus={(e) => e.target.select()}
            aria-label="Página"
            style="width:{Math.max(2, String(campoPagina).length) + 1.2}ch"
          />
          <span class="de">/ {n}</span>
        </span>
        <button type="button" class="ico" title="Página siguiente (→)" onclick={() => irA(vista.pagina + 1)} disabled={vista.pagina >= n - 1}>
          <ChevronRight size={17} strokeWidth={1.7} />
        </button>
        <span class="sep"></span>
        <button type="button" class="ico" title="Alejar (Ctrl −)" onclick={() => zoomPaso(-1)}><Minus size={16} strokeWidth={1.7} /></button>
        <button type="button" class="zoom num" title="Tamaño real (Ctrl 1)" onclick={() => ponerZoom(1)}>{Math.round(vista.zoom * 100)} %</button>
        <button type="button" class="ico" title="Acercar (Ctrl +)" onclick={() => zoomPaso(1)}><Plus size={16} strokeWidth={1.7} /></button>
        <button type="button" class="ico" class:activo={vista.ajuste === "ancho"} title="Ajustar al ancho (Ctrl 0)" onclick={() => (vista.ajuste = "ancho")}>
          <MoveHorizontal size={16} strokeWidth={1.7} />
        </button>
        <button type="button" class="ico" class:activo={vista.ajuste === "pagina"} title="Página entera" onclick={() => (vista.ajuste = "pagina")}>
          <Maximize size={15} strokeWidth={1.7} />
        </button>
      </div>
    {/if}

    <div class="grupo derecha">
      <button type="button" class="ico" title={ajustes.tema === "dark" ? "Tema claro" : "Tema oscuro"} onclick={cambiarTema}>
        {#if ajustes.tema === "dark"}<Sun size={16} strokeWidth={1.7} />{:else}<Moon size={16} strokeWidth={1.7} />{/if}
      </button>
      <span class="sep"></span>
      <Controles />
    </div>
  </header>

  <main>
    {#if doc.actual}
      {#if ajustes.lateral}
        <aside><Miniaturas /></aside>
      {/if}
      <Visor />
    {:else}
      <div class="vacio mesa" data-fondo={ajustes.fondo}>
        <div class="centro">
          <p class="marca grande">tuna-read<i>.</i></p>
          {#if doc.cargando}
            <p class="pista"><LoaderCircle size={16} class="gira" /> Abriendo…</p>
          {:else}
            <p class="pista">Arrastra un PDF aquí o</p>
            <button type="button" class="abrir" onclick={pedirArchivo}>
              <FolderOpen size={16} strokeWidth={1.8} /> Abrir PDF <kbd>Ctrl O</kbd>
            </button>
          {/if}
          {#if doc.error}<p class="error">{doc.error}</p>{/if}
        </div>
      </div>
    {/if}
    {#if arrastrando}<div class="soltar"><span>Suelta para abrir</span></div>{/if}
  </main>
</div>

<style>
  .app { height: 100vh; display: flex; flex-direction: column; }
  header {
    height: 52px; flex: none; display: flex; align-items: center; gap: 10px; padding-left: 16px;
    background: var(--win); border-bottom: 1px solid var(--line); position: relative; z-index: 5;
  }
  .logo { font-size: 24px; padding-right: 4px; }
  .grupo { display: flex; align-items: center; gap: 2px; }
  .derecha { margin-left: auto; }
  .titulo { flex: 1; min-width: 0; display: flex; align-items: center; justify-content: center; gap: 4px; height: 100%; }
  .nombre { font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .cerrar { height: 22px; min-width: 22px; padding: 0; color: var(--ink3); }
  .paginas { display: flex; align-items: center; gap: 4px; padding: 0 2px; font-size: var(--fs-small); color: var(--ink2); }
  .paginas input {
    height: 26px; min-width: 3ch; text-align: center; border: 1px solid var(--line2); border-radius: 7px;
    background: var(--field); font-size: var(--fs-small); font-variant-numeric: tabular-nums; padding: 0 4px;
  }
  .paginas input:focus { border-color: var(--ink3); }
  .de { white-space: nowrap; }
  .zoom {
    height: 30px; min-width: 54px; border: 0; border-radius: 8px; background: transparent; color: var(--ink2);
    font-size: var(--fs-small); font-weight: 600;
  }
  .zoom:hover { background: var(--chip); color: var(--ink); }

  main { flex: 1; min-height: 0; display: flex; position: relative; }
  aside { width: 172px; flex: none; background: var(--side); border-right: 1px solid var(--line); }

  .vacio { flex: 1; display: grid; place-items: center; }
  .centro { text-align: center; animation: tf-up .35s ease-out; }
  .grande { font-size: 64px; margin: 0 0 14px; }
  .pista { color: var(--ink2); margin: 0 0 12px; display: flex; align-items: center; justify-content: center; gap: 8px; }
  .abrir {
    display: inline-flex; align-items: center; gap: 8px; height: 36px; padding: 0 14px; border: 0; border-radius: 10px;
    background: var(--ink); color: var(--win); font-weight: 600; box-shadow: var(--pastilla); transition: transform .12s;
  }
  .abrir:hover { transform: translateY(-1px); }
  .abrir:active { transform: none; }
  kbd { font: 500 var(--fs-meta) var(--mono); opacity: .6; }
  .error { color: var(--red); margin-top: 14px; max-width: 420px; }
  .soltar {
    position: absolute; inset: 10px; border: 2px dashed var(--ink3); border-radius: 14px; display: grid; place-items: center;
    background: color-mix(in srgb, var(--win) 75%, transparent); pointer-events: none; animation: tf-fade .15s;
  }
  .soltar span { font: 400 28px var(--mano); }
  :global(.gira) { animation: girar 0.9s linear infinite; }
  @keyframes girar { to { rotate: 360deg; } }
</style>
