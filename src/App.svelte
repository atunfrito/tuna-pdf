<script>
  import {
    FolderOpen, PanelLeft, Minus, Plus, MoveHorizontal, Maximize, Sun, Moon, X, ChevronLeft, ChevronRight, LoaderCircle, Search,
    BookOpen, Columns2, Rows3, Ellipsis, Info, Combine, Settings, Command, FileText, Printer, Save, LayoutGrid, Undo2, Redo2, Pencil,
    Lock, BadgeCheck, Ruler, Minimize2, Strikethrough, Copy, TextSelect, Highlighter, Underline, FileDown, Scissors, ScanText, GitCompare, Presentation, Palette, Eraser,
  } from "@lucide/svelte";
  import Acciones from "./componentes/Acciones.svelte";
  import Comparar from "./componentes/Comparar.svelte";
  import Presentacion from "./componentes/Presentacion.svelte";
  import Imprimir from "./componentes/Imprimir.svelte";
  import Menu from "./componentes/Menu.svelte";
  import Ajustes from "./componentes/Ajustes.svelte";
  import Controles from "./componentes/Controles.svelte";
  import Segmentado from "./componentes/Segmentado.svelte";
  import Visor from "./componentes/Visor.svelte";
  import Lateral from "./componentes/Lateral.svelte";
  import Herramientas from "./componentes/Herramientas.svelte";
  import Buscar from "./componentes/Buscar.svelte";
  import Organizar from "./componentes/Organizar.svelte";
  import Firma from "./componentes/Firma.svelte";
  import Dialogos from "./componentes/Dialogos.svelte";
  import Paleta from "./componentes/Paleta.svelte";
  import Avisos from "./componentes/Avisos.svelte";
  import { ajustes, cargarAjustes, guardar as guardarAjustes, ponerTema, cambiarTema, enTauri, fallo } from "./lib/ajustes.svelte.js";
  import {
    doc, activa, abrir, pedirArchivo, cerrar, irA, zoomPaso, ponerZoom, guardar, deshacer, quitarReciente, unirPdfs, urlPagina, avisar, buscar as buscarDoc,
  } from "./lib/pdf.svelte.js";
  import { t } from "./lib/i18n.svelte.js";
  import logo from "./assets/logo.svg";

  let arrastrando = $state(false);
  let campoPagina = $state("");
  let dialogo = $state(null); // clave | propiedades | ajustes
  let firma = $state(false);
  let paleta = $state(false);
  let menu = $state(null); // { x, y, opciones } del menú abierto
  let visor = $state();
  let accion = $state(null); // propiedades | proteger | firmar | comprimir | exportar | dividir | ocr
  let comparar = $state(null); // ruta del otro PDF
  let presentando = $state(false);
  let imprimiendo = $state(false);

  async function elegirComparar() {
    const { open } = await import("@tauri-apps/plugin-dialog");
    const r = await open({ filters: [{ name: "PDF", extensions: ["pdf"] }] });
    if (r) comparar = r;
  }

  const p = $derived(activa());
  const n = $derived(p?.paginas.length ?? 0);
  const etiqueta = $derived(p?.paginas[p.vista.pagina]?.label ?? "");

  $effect(() => {
    campoPagina = etiqueta;
  });
  $effect(() => {
    const titulo = p ? `${p.nombre} · tuna-read` : "tuna-read";
    document.title = titulo;
    if (enTauri) import("@tauri-apps/api/window").then(({ getCurrentWindow }) => getCurrentWindow().setTitle(titulo));
  });
  $effect(() => {
    if (doc.pideClave) dialogo = "clave";
    else if (dialogo === "clave") dialogo = null;
  });

  // Arranque: ajustes, los PDF de la línea de órdenes, arrastrar archivos y
  // preguntar por lo que esté sin guardar al cerrar la ventana.
  $effect(() => {
    cargarAjustes();
    if (fallo) avisar(t("No se ha podido cargar el motor de PDF."), "err", fallo);
    if (!enTauri) return;
    const quitar = [];
    (async () => {
      const { invoke } = await import("@tauri-apps/api/core");
      const { listen } = await import("@tauri-apps/api/event");
      const { getCurrentWebview } = await import("@tauri-apps/api/webview");
      const { getCurrentWindow } = await import("@tauri-apps/api/window");
      for (const r of await invoke("archivos_iniciales")) await abrir(r);
      quitar.push(await listen("abrir-archivo", (e) => abrir(e.payload)));
      quitar.push(
        await getCurrentWebview().onDragDropEvent((e) => {
          const tipo = e.payload.type;
          arrastrando = tipo === "enter" || tipo === "over";
          if (tipo === "drop") for (const r of e.payload.paths.filter((x) => x.toLowerCase().endsWith(".pdf"))) abrir(r);
        }),
      );
      quitar.push(
        await getCurrentWindow().onCloseRequested(async (e) => {
          for (let i = doc.pestanas.length - 1; i >= 0; i--) {
            if (doc.pestanas[i].estado.sucio && !(await cerrar(i))) return e.preventDefault();
          }
          doc.pestanas.forEach((x) => (x.estado.sucio = false));
        }),
      );
    })();
    return () => quitar.forEach((q) => q());
  });

  function irAEtiqueta() {
    const v = campoPagina.trim();
    let i = p.paginas.findIndex((x) => x.label === v);
    if (i < 0 && /^\d+$/.test(v)) i = Number(v) - 1;
    if (i >= 0 && i < n) irA(i);
    else campoPagina = etiqueta;
  }

  const alternarLateral = () => ((ajustes.lateral = !ajustes.lateral), guardarAjustes());
  const alternarHerramientas = () => ((ajustes.herramientas = !ajustes.herramientas), guardarAjustes());

  async function leer(si = !doc.leer) {
    doc.leer = si;
    if (enTauri) {
      const { getCurrentWindow } = await import("@tauri-apps/api/window");
      getCurrentWindow().setFullscreen(si);
    }
  }

  const imprimir = () => p && (imprimiendo = true);

  // Menú «más» (Menu.svelte, el de tuna-fonts), anclado bajo su botón.
  function abrirMas(e) {
    if (menu?.de === "mas") return (menu = null);
    const r = e.currentTarget.getBoundingClientRect();
    const o = [
      { texto: t("Acciones"), icono: Command, atajo: "Ctrl K", accion: () => (paleta = true) },
      { texto: t("Unir varios PDF en uno"), icono: Combine, accion: unirPdfs },
    ];
    if (p) {
      o.push(
        { separador: true, titulo: t("Documento") },
        { texto: t("Guardar como"), icono: Save, atajo: "Ctrl Shift S", accion: () => guardar(p, true) },
        { texto: t("Imprimir"), icono: Printer, atajo: "Ctrl P", accion: imprimir },
        { texto: t("Organizar páginas"), icono: LayoutGrid, atajo: "Ctrl G", accion: () => (doc.organizar = true) },
        { texto: t("Presentación"), icono: Presentation, atajo: "F5", accion: () => (presentando = true) },
        { texto: t("Propiedades"), icono: Info, accion: () => (accion = "propiedades") },
        { separador: true, titulo: t("Herramientas") },
        { texto: t("Tachar texto"), icono: Strikethrough, atajo: "S", accion: () => (doc.herramienta = "tachar") },
        { texto: t("Tachado seguro"), icono: Eraser, atajo: "X", accion: () => (doc.herramienta = "tachar_seguro") },
        { texto: t("Medir"), icono: Ruler, atajo: "M", accion: () => (doc.herramienta = "medir") },
        { texto: t("Reconocer texto (OCR)"), icono: ScanText, accion: () => (accion = "ocr") },
        { separador: true, titulo: t("Proteger y compartir") },
        { texto: t("Contraseña"), icono: Lock, accion: () => (accion = "proteger") },
        { texto: t("Firmar con certificado"), icono: BadgeCheck, accion: () => (accion = "firmar") },
        { texto: t("Comprimir"), icono: Minimize2, accion: () => (accion = "comprimir") },
        { texto: t("Exportar"), icono: FileDown, accion: () => (accion = "exportar") },
        { texto: t("Dividir"), icono: Scissors, accion: () => (accion = "dividir") },
        { texto: t("Comparar con otro PDF"), icono: GitCompare, accion: elegirComparar },
      );
    }
    o.push({ separador: true, texto: t("Ajustes"), icono: Settings, accion: () => (dialogo = "ajustes") });
    menu = { de: "mas", x: r.right - 250, y: r.bottom + 6, opciones: o, ancho: 250 };
  }

  // Clic derecho sobre la página.
  function menuPagina(e, haySeleccion) {
    const o = [
      { texto: t("Copiar"), icono: Copy, atajo: "Ctrl C", desactivada: !haySeleccion, accion: () => visor?.copiar() },
      { texto: t("Seleccionar todo"), icono: TextSelect, atajo: "Ctrl A", accion: () => visor?.seleccionarTodo() },
    ];
    if (haySeleccion) {
      o.push(
        { separador: true, texto: t("Resaltar"), icono: Highlighter, accion: () => visor?.marcarSeleccion("resaltar") },
        { texto: t("Subrayar"), icono: Underline, accion: () => visor?.marcarSeleccion("subrayar") },
        { texto: t("Tachar texto"), icono: Strikethrough, accion: () => visor?.marcarSeleccion("tachar") },
        { texto: t("Buscar en el documento"), icono: Search, accion: async () => {
          const txt = (await visor?.textoSeleccionado())?.trim().slice(0, 80);
          if (txt) { p.busqueda.q = txt; doc.buscar = true; buscarDoc(p); }
        } },
      );
    }
    o.push(
      { separador: true, texto: t("Imprimir"), icono: Printer, atajo: "Ctrl P", accion: imprimir },
      { texto: t("Propiedades"), icono: Info, accion: () => (accion = "propiedades") },
    );
    menu = { de: "pagina", x: e.clientX, y: e.clientY, opciones: o };
  }

  const herramientaTecla = { v: "seleccionar", h: "resaltar", u: "subrayar", s: "tachar", n: "nota", t: "texto", p: "dibujar", r: "forma", e: "goma", f: "firmar", x: "tachar_seguro", m: "medir" };

  function teclas(e) {
    const enCampo = e.target.closest("input, textarea");
    const k = e.key.toLowerCase();
    if (e.ctrlKey && k === "k") return e.preventDefault(), (paleta = !paleta);
    if (e.ctrlKey && k === "o") return e.preventDefault(), pedirArchivo();
    if (e.key === "F4") return e.preventDefault(), alternarLateral();
    if (e.key === "F11") return e.preventDefault(), leer();
    if (e.key === "F5" && p) return e.preventDefault(), (presentando = true);
    if (e.key === "Escape" && doc.leer) return leer(false);
    if (e.ctrlKey && e.key === "Tab" && doc.pestanas.length > 1) {
      e.preventDefault();
      doc.activa = (doc.activa + (e.shiftKey ? -1 : 1) + doc.pestanas.length) % doc.pestanas.length;
      return;
    }
    if (!p) return;
    if (e.ctrlKey && k === "w") return e.preventDefault(), cerrar();
    if (e.ctrlKey && k === "s") return e.preventDefault(), guardar(p, e.shiftKey);
    if (e.ctrlKey && k === "p") return e.preventDefault(), imprimir();
    if (e.ctrlKey && k === "f") return e.preventDefault(), (doc.buscar = true);
    if (e.ctrlKey && k === "g") return e.preventDefault(), (doc.organizar = !doc.organizar);
    if (e.ctrlKey && (k === "+" || k === "=")) return e.preventDefault(), zoomPaso(1);
    if (e.ctrlKey && k === "-") return e.preventDefault(), zoomPaso(-1);
    if (e.ctrlKey && k === "0") return e.preventDefault(), (p.vista.ajuste = "ancho");
    if (e.ctrlKey && k === "1") return e.preventDefault(), ponerZoom(1);
    if (enCampo) return;
    if (e.ctrlKey && k === "z") return e.preventDefault(), deshacer(p, e.shiftKey);
    if (e.ctrlKey && k === "y") return e.preventDefault(), deshacer(p, true);
    if (e.ctrlKey && k === "c" && p.seleccion) return e.preventDefault(), visor?.copiar();
    if (e.ctrlKey && k === "a" && !doc.organizar) return e.preventDefault(), visor?.seleccionarTodo();
    if (doc.organizar) return;
    if (e.key === "Escape") return (p.seleccion = null), (doc.herramienta = "seleccionar");
    if (!e.ctrlKey && !e.altKey && herramientaTecla[k]) {
      if (k === "f" && !ajustes.firma?.trazos?.length) return (firma = true);
      return (doc.herramienta = herramientaTecla[k]);
    }
    if (e.key === "ArrowRight" || (e.key === "PageDown" && p.vista.ajuste === "pagina")) return e.preventDefault(), irA(p.vista.pagina + (p.vista.modo === "doble" ? 2 : 1));
    if (e.key === "ArrowLeft" || (e.key === "PageUp" && p.vista.ajuste === "pagina")) return e.preventDefault(), irA(p.vista.pagina - (p.vista.modo === "doble" ? 2 : 1));
    if (e.key === "Home" && e.ctrlKey) return e.preventDefault(), irA(0);
    if (e.key === "End" && e.ctrlKey) return e.preventDefault(), irA(n - 1);
  }

  // Acciones para Ctrl K.
  const acciones = $derived([
    { nombre: t("Abrir PDF"), icono: FolderOpen, atajo: "Ctrl O", hacer: pedirArchivo },
    { nombre: t("Unir varios PDF en uno"), icono: Combine, hacer: unirPdfs },
    ...(p
      ? [
          { id: "ir", nombre: t("Página"), icono: FileText, hacer: (x) => irA(x - 1), oculta: true },
          { nombre: t("Buscar en el documento"), icono: Search, atajo: "Ctrl F", hacer: () => (doc.buscar = true) },
          { nombre: t("Guardar"), icono: Save, atajo: "Ctrl S", hacer: () => guardar(p) },
          { nombre: t("Guardar como (Ctrl Shift S)"), icono: Save, hacer: () => guardar(p, true) },
          { nombre: t("Imprimir (Ctrl P)"), icono: Printer, hacer: imprimir },
          { nombre: t("Organizar páginas"), icono: LayoutGrid, atajo: "Ctrl G", hacer: () => (doc.organizar = true) },
          { nombre: t("Deshacer (Ctrl Z)"), icono: Undo2, hacer: () => deshacer(p) },
          { nombre: t("Rehacer (Ctrl Y)"), icono: Redo2, hacer: () => deshacer(p, true) },
          { nombre: t("Primera página"), icono: FileText, atajo: "Ctrl Inicio", hacer: () => irA(0) },
          { nombre: t("Última página"), icono: FileText, atajo: "Ctrl Fin", hacer: () => irA(n - 1) },
          { nombre: t("Ajustar al ancho"), icono: MoveHorizontal, atajo: "Ctrl 0", hacer: () => (p.vista.ajuste = "ancho") },
          { nombre: t("Página entera"), icono: Maximize, hacer: () => (p.vista.ajuste = "pagina") },
          { nombre: t("Dos páginas"), icono: Columns2, hacer: () => (p.vista.modo = p.vista.modo === "doble" ? "continua" : "doble") },
          { nombre: t("Modo lectura (F11)"), icono: BookOpen, atajo: "F11", hacer: () => leer(true) },
          { nombre: t("Firmar (F)"), icono: Pencil, hacer: () => (ajustes.firma ? (doc.herramienta = "firmar") : (firma = true)) },
          { nombre: t("Cambiar firma"), icono: Pencil, hacer: () => (firma = true) },
          { nombre: t("Propiedades"), icono: Info, hacer: () => (accion = "propiedades") },
          { nombre: t("Contraseña"), icono: Lock, hacer: () => (accion = "proteger") },
          { nombre: t("Firmar con certificado"), icono: BadgeCheck, hacer: () => (accion = "firmar") },
          { nombre: t("Reconocer texto (OCR)"), icono: ScanText, hacer: () => (accion = "ocr") },
          { nombre: t("Tachado seguro (X)"), icono: Eraser, hacer: () => (doc.herramienta = "tachar_seguro") },
          { nombre: t("Medir (M)"), icono: Pencil, hacer: () => (doc.herramienta = "medir") },
          { nombre: t("Comprimir"), icono: Minimize2, hacer: () => (accion = "comprimir") },
          { nombre: t("Exportar"), icono: FileDown, hacer: () => (accion = "exportar") },
          { nombre: t("Dividir"), icono: Scissors, hacer: () => (accion = "dividir") },
          { nombre: t("Comparar con otro PDF"), icono: GitCompare, hacer: elegirComparar },
          { nombre: t("Presentación"), icono: Presentation, atajo: "F5", hacer: () => (presentando = true) },
          { nombre: t("Borrar formulario"), icono: Eraser, hacer: () => import("./lib/pdf.svelte.js").then((m) => m.cambiar(p, "borrar_formulario", {}, { todas: true })) },
          { nombre: t("Cerrar pestaña (Ctrl W)"), icono: X, hacer: () => cerrar() },
        ]
      : []),
    { nombre: t("Panel lateral (F4)"), icono: PanelLeft, hacer: alternarLateral },
    { nombre: t("Herramientas"), icono: Pencil, hacer: alternarHerramientas },
    { nombre: t("Cambiar tema"), icono: ajustes.tema === "dark" ? Sun : Moon, hacer: cambiarTema },
    { nombre: t("Colores de lectura"), icono: Palette, hacer: () => ((ajustes.lectura = { normal: "sepia", sepia: "noche", noche: "gris", gris: "normal" }[ajustes.lectura] ?? "normal"), guardarAjustes()) },
    { nombre: t("Ajustes"), icono: Settings, hacer: () => (dialogo = "ajustes") },
  ]);
</script>

<svelte:window onkeydown={teclas} />

<div class="app" class:leyendo={doc.leer}>
  {#if !doc.leer}
    <header data-tauri-drag-region>
      <span class="logo" data-tauri-drag-region><img src={logo} alt="" draggable="false" /><span class="marca">tuna-read<i>.</i></span></span>
      <div class="grupo">
        <button type="button" class="ico" class:activo={ajustes.lateral && p} title={t("Panel lateral (F4)")} onclick={alternarLateral} disabled={!p}>
          <PanelLeft size={17} strokeWidth={1.75} />
        </button>
        <button type="button" class="ico" title={t("Abrir PDF (Ctrl O)")} onclick={pedirArchivo}><FolderOpen size={17} strokeWidth={1.75} /></button>
      </div>

      <div class="pestanas" data-tauri-drag-region>
        {#each doc.pestanas as x, i (x.id)}
          <div class="pestana" class:activa={i === doc.activa} title={x.ruta}>
            <button type="button" class="nombre" onclick={() => ((doc.activa = i), (doc.organizar = false))} onauxclick={(e) => e.button === 1 && cerrar(i)}>
              {#if x.estado.sucio}<span class="punto" title={t("Sin guardar")}></span>{/if}
              <span class="txt">{x.titulo && doc.pestanas.length === 1 ? x.titulo : x.nombre.replace(/\.pdf$/i, "")}</span>
            </button>
            <button type="button" class="x" title={t("Cerrar pestaña (Ctrl W)")} onclick={() => cerrar(i)}><X size={12} strokeWidth={2} /></button>
          </div>
        {/each}
      </div>

      {#if p}
        <div class="grupo">
          <button type="button" class="ico" title={t("Página anterior (←)")} onclick={() => irA(p.vista.pagina - 1)} disabled={p.vista.pagina === 0}><ChevronLeft size={17} strokeWidth={1.75} /></button>
          <span class="paginas num">
            <input
              bind:value={campoPagina}
              onkeydown={(e) => e.key === "Enter" && (irAEtiqueta(), e.target.blur())}
              onblur={() => (campoPagina = etiqueta)}
              onfocus={(e) => e.target.select()}
              aria-label={t("Página")}
              style="width:{Math.max(2, String(campoPagina).length) + 1.4}ch"
            />
            <span class="de">/ {n}</span>
          </span>
          <button type="button" class="ico" title={t("Página siguiente (→)")} onclick={() => irA(p.vista.pagina + 1)} disabled={p.vista.pagina >= n - 1}><ChevronRight size={17} strokeWidth={1.75} /></button>
          <span class="sep"></span>
          <button type="button" class="ico" title={t("Alejar (Ctrl −)")} onclick={() => zoomPaso(-1)}><Minus size={16} strokeWidth={1.75} /></button>
          <button type="button" class="zoom num" title={t("Tamaño real (Ctrl 1)")} onclick={() => ponerZoom(1)}>{Math.round(p.vista.zoom * 100)} %</button>
          <button type="button" class="ico" title={t("Acercar (Ctrl +)")} onclick={() => zoomPaso(1)}><Plus size={16} strokeWidth={1.75} /></button>
          <span class="seg">
            <Segmentado
              opciones={[
                { valor: "ancho", icono: MoveHorizontal, titulo: t("Ajustar al ancho (Ctrl 0)") },
                { valor: "pagina", icono: Maximize, titulo: t("Página entera") },
              ]}
              valor={p.vista.ajuste}
              onelegir={(v) => (p.vista.ajuste = v)}
              ancho={30}
            />
          </span>
          <span class="seg">
            <Segmentado
              opciones={[
                { valor: "continua", icono: Rows3, titulo: t("Página") },
                { valor: "doble", icono: Columns2, titulo: t("Dos páginas") },
              ]}
              valor={p.vista.modo}
              onelegir={(v) => (p.vista.modo = v)}
              ancho={30}
            />
          </span>
          <span class="sep"></span>
          <button type="button" class="ico" class:activo={doc.buscar} title={t("Buscar (Ctrl F)")} onclick={() => (doc.buscar = !doc.buscar)}><Search size={16} strokeWidth={1.75} /></button>
          <button type="button" class="ico" class:activo={ajustes.herramientas} title={t("Herramientas")} onclick={alternarHerramientas}><Pencil size={16} strokeWidth={1.75} /></button>
          <button type="button" class="ico" title={t("Modo lectura (F11)")} onclick={() => leer(true)}><BookOpen size={16} strokeWidth={1.75} /></button>
        </div>
      {/if}

      <div class="grupo derecha">
        <button type="button" class="ico" class:activo={menu?.de === "mas"} title={t("Más")} onclick={abrirMas}><Ellipsis size={17} strokeWidth={1.75} /></button>
        <Segmentado
          opciones={[
            { valor: "light", icono: Sun, titulo: t("Tema claro") },
            { valor: "dark", icono: Moon, titulo: t("Tema oscuro") },
          ]}
          valor={ajustes.tema}
          onelegir={ponerTema}
          ancho={30}
        />
        <span class="sep"></span>
        <Controles />
      </div>
    </header>
    {#if p && ajustes.herramientas && !doc.organizar}
      <Herramientas {p} onfirma={() => (firma = true)} />
    {/if}
  {/if}

  <main>
    {#if p}
      {#if ajustes.lateral && !doc.leer && !doc.organizar}
        <Lateral {p} />
      {/if}
      {#if doc.organizar}
        {#key p.id}<Organizar {p} />{/key}
      {:else}
        {#key p.id}<Visor {p} bind:this={visor} onfirma={() => (firma = true)} onmenu={menuPagina} />{/key}
        {#if comparar}<Comparar {p} ruta={comparar} oncerrar={() => (comparar = null)} />{/if}
        {#if doc.buscar && !doc.leer}<Buscar {p} />{/if}
      {/if}
      {#if doc.leer}
        <div class="salir-leer flotante">
          <span class="num">{etiqueta} / {n}</span>
          <button type="button" class="boton" onclick={() => leer(false)}>Esc</button>
        </div>
      {/if}
    {:else}
      <div class="vacio mesa" data-fondo={ajustes.fondo}>
        <div class="centro">
          <img class="logo-grande" src={logo} alt="" draggable="false" />
          <p class="marca grande">tuna-read<i>.</i></p>
          {#if doc.cargando}
            <p class="pista"><LoaderCircle size={16} class="gira" /> {t("Abriendo…")}</p>
          {:else}
            <p class="pista">{t("Arrastra un PDF aquí o")}</p>
            <button type="button" class="boton principal grande-b" onclick={pedirArchivo}>
              <FolderOpen size={15} strokeWidth={2} />{t("Abrir PDF")}<kbd>Ctrl O</kbd>
            </button>
          {/if}
          {#if doc.error}<p class="error">{doc.error}</p>{/if}
          {#if ajustes.recientes.length}
            <div class="recientes">
              <div class="etiqueta">{t("Recientes")}</div>
              {#each ajustes.recientes as r (r.ruta)}
                <div class="reciente">
                  <button type="button" class="op" onclick={() => abrir(r.ruta)} title={r.ruta}>
                    <FileText size={15} strokeWidth={1.75} /><span class="txt">{r.nombre}</span><span class="pag num">{r.pagina + 1}</span>
                  </button>
                  <button type="button" class="ico quitar" title={t("Quitar de recientes")} onclick={() => quitarReciente(r.ruta)}><X size={13} strokeWidth={2} /></button>
                </div>
              {/each}
            </div>
          {/if}
        </div>
      </div>
    {/if}
    {#if arrastrando}<div class="soltar"><span>{t("Suelta para abrir")}</span></div>{/if}
    <Avisos />
  </main>
</div>

{#if dialogo === "clave"}<Dialogos oncerrar={() => (dialogo = null)} />{/if}
{#if dialogo === "ajustes"}<Ajustes oncerrar={() => (dialogo = null)} />{/if}
{#if menu}<Menu x={menu.x} y={menu.y} opciones={menu.opciones} ancho={menu.ancho} oncerrar={() => (menu = null)} />{/if}
{#if firma}<Firma oncerrar={() => (firma = false)} />{/if}
{#if accion && p}<Acciones tipo={accion} oncerrar={() => (accion = null)} />{/if}
{#if presentando && p}<Presentacion {p} oncerrar={() => (presentando = false)} />{/if}
{#if paleta}<Paleta {acciones} oncerrar={() => (paleta = false)} />{/if}
{#if imprimiendo && p}<Imprimir oncerrar={() => (imprimiendo = false)} />{/if}

<style>
  .app { height: 100vh; display: flex; flex-direction: column; }
  header {
    height: 52px; flex: none; display: flex; align-items: center; gap: 8px; padding-left: 16px;
    background: var(--win); border-bottom: 1px solid var(--line); position: relative; z-index: 5;
  }
  .logo { display: flex; align-items: center; gap: 8px; padding-right: 4px; font-size: 24px; }
  .logo img { width: 26px; height: 26px; display: block; pointer-events: none; }
  .logo-grande { width: 96px; height: 96px; display: block; margin: 0 auto 10px; filter: drop-shadow(0 8px 18px rgba(155, 11, 34, 0.25)); }
  .grupo { display: flex; align-items: center; gap: 2px; }
  .derecha { margin-left: auto; gap: 6px; }
  .seg { margin-left: 4px; display: flex; }
  .pestanas { flex: 1; min-width: 60px; height: 100%; display: flex; align-items: center; gap: 4px; overflow-x: auto; scrollbar-width: none; padding: 0 6px; }
  .pestana {
    display: flex; align-items: center; height: 30px; max-width: 220px; min-width: 0; border-radius: 999px; padding-right: 3px;
    transition: background-color .15s; flex: 0 1 auto;
  }
  .pestana:hover { background: var(--hov); }
  .pestana.activa { background: var(--chip); }
  .pestana .nombre { min-width: 0; display: flex; align-items: center; gap: 7px; height: 100%; padding: 0 6px 0 12px; border: 0; background: none; color: var(--ink2); font-size: var(--fs-small); }
  .pestana.activa .nombre { color: var(--ink); font-weight: 600; }
  .pestana .txt { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .punto { width: 6px; height: 6px; border-radius: 50%; background: var(--ink2); flex: none; }
  .x { width: 22px; height: 22px; flex: none; border: 0; border-radius: 999px; background: none; color: var(--ink3); display: grid; place-items: center; padding: 0; opacity: 0; transition: opacity .15s, background-color .15s; }
  .pestana:hover .x, .pestana.activa .x { opacity: 1; }
  .x:hover { background: var(--line2); color: var(--ink); }
  .paginas { display: flex; align-items: center; gap: 4px; padding: 0 2px; font-size: var(--fs-small); color: var(--ink2); }
  .paginas input {
    height: 26px; min-width: 3ch; text-align: center; border: 1px solid var(--line2); border-radius: 8px;
    background: var(--field); font-size: var(--fs-small); font-variant-numeric: tabular-nums; padding: 0 4px;
  }
  .paginas input:focus { border-color: var(--ink3); }
  .de { white-space: nowrap; }
  .zoom { height: 30px; min-width: 52px; border: 0; border-radius: 999px; background: transparent; color: var(--ink2); font-size: var(--fs-small); font-weight: 600; }
  .zoom:hover { background: var(--hov); color: var(--ink); }

  main { flex: 1; min-height: 0; display: flex; position: relative; }
  .vacio { flex: 1; display: grid; place-items: center; overflow-y: auto; }
  .centro { text-align: center; animation: tf-up .35s ease-out; width: 360px; padding: 24px 0; }
  .grande { font-size: 64px; margin: 0 0 14px; }
  .pista { color: var(--ink2); margin: 0 0 12px; display: flex; align-items: center; justify-content: center; gap: 8px; }
  .grande-b { height: 36px; padding: 0 16px; font-size: var(--fs-body); }
  .grande-b kbd { color: inherit; opacity: .55; }
  .error { color: var(--red); margin-top: 14px; }
  .recientes { margin-top: 34px; text-align: left; }
  .recientes .etiqueta { padding: 0 10px 6px; }
  .reciente { display: flex; align-items: center; border-radius: 7px; }
  .reciente:hover { background: var(--hov); }
  .reciente .op { background: none; color: var(--ink2); }
  .reciente .op:hover { color: var(--ink); }
  .pag { color: var(--ink3); font-size: var(--fs-meta); }
  .quitar { height: 24px; min-width: 24px; padding: 0; opacity: 0; }
  .reciente:hover .quitar { opacity: 1; }
  .soltar {
    position: absolute; inset: 10px; border: 2px dashed var(--ink3); border-radius: 14px; display: grid; place-items: center;
    background: color-mix(in srgb, var(--win) 75%, transparent); pointer-events: none; animation: tf-fade .15s; z-index: 30;
  }
  .soltar span { font: 400 28px var(--mano); }
  .salir-leer { position: absolute; bottom: 16px; right: 22px; display: flex; align-items: center; gap: 10px; padding: 5px 5px 5px 12px; font-size: var(--fs-small); color: var(--ink2); opacity: .2; transition: opacity .2s; }
  .salir-leer:hover { opacity: 1; }
  :global(.gira) { animation: girar 0.9s linear infinite; }
  @keyframes girar { to { rotate: 360deg; } }

</style>
