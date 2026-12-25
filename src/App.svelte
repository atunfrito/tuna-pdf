<script>
  // Distribución como la de PdfCraft, con el diseño de tuna-fonts:
  //  · arriba, Inicio, las pestañas de archivo y «Abrir»;
  //  · debajo, «Menú», los modos (todas · leer · editar · convertir · firmar), el
  //    buscador de acciones y guardar, imprimir, propiedades;
  //  · a la izquierda, el panel de herramientas del modo;
  //  · sobre el documento, la paleta flotante de anotar;
  //  · a la derecha, el panel abierto desde el riel (con página y zoom abajo).
  import {
    FolderOpen, PanelLeft, Sun, Moon, X, Plus, Search, Columns2, BookOpen, Ellipsis, Info, Combine, Settings, Command, FileText, Printer, Save,
    LayoutGrid, Undo2, Redo2, Lock, BadgeCheck, Ruler, Minimize2, Strikethrough, Copy, TextSelect, Highlighter, Underline, FileDown, Scissors,
    ScanText, GitCompare, Presentation, Palette, Eraser, MessageSquarePlus, PenLine, Type, FileOutput, ShieldCheck, Signature, Bookmark,
    TextCursorInput, Home, MoveHorizontal, Maximize,
  } from "@lucide/svelte";
  import Actualizacion from "./componentes/Actualizacion.svelte";
  import { iniciarActualizador } from "./lib/actualizador.svelte.js";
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
  import Riel from "./componentes/Riel.svelte";
  import Herramientas from "./componentes/Herramientas.svelte";
  import PanelHerramientas from "./componentes/PanelHerramientas.svelte";
  import Inicio from "./componentes/Inicio.svelte";
  import Buscar from "./componentes/Buscar.svelte";
  import Organizar from "./componentes/Organizar.svelte";
  import Firma from "./componentes/Firma.svelte";
  import Dialogos from "./componentes/Dialogos.svelte";
  import Paleta from "./componentes/Paleta.svelte";
  import Avisos from "./componentes/Avisos.svelte";
  import { ajustes, cargarAjustes, guardar as guardarAjustes, ponerTema, cambiarTema, enTauri, fallo } from "./lib/ajustes.svelte.js";
  import {
    doc, activa, abrir, pedirArchivo, cerrar, irA, zoomPaso, ponerZoom, guardar, deshacer, unirPdfs, avisar, buscar as buscarDoc, cambiar,
  } from "./lib/pdf.svelte.js";
  import { t } from "./lib/i18n.svelte.js";
  import { slide } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  // Paneles laterales: se deslizan al abrir y cerrar (nada si se pide menos movimiento).
  const quieto = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const desliza = (nodo) => slide(nodo, { axis: "x", duration: quieto ? 0 : 220, easing: cubicOut });
  import logo from "./assets/logo.svg";

  let arrastrando = $state(false);
  let dialogo = $state(null); // clave | ajustes
  let firma = $state(false);
  let paleta = $state(false);
  let menu = $state(null); // { de, x, y, opciones, ancho }
  let visor = $state();
  let accion = $state(null); // propiedades | proteger | firmar | comprimir | exportar | dividir | ocr
  let comparar = $state(null); // ruta del otro PDF
  let presentando = $state(false);
  let imprimiendo = $state(false);

  const p = $derived(activa());
  const n = $derived(p?.paginas.length ?? 0);
  const etiqueta = $derived(p?.paginas[p.vista.pagina]?.label ?? "");

  $effect(() => {
    const titulo = p ? `${p.nombre} · tuna-pdf` : "tuna-pdf";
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
    const listos = cargarAjustes();
    listos.then(iniciarActualizador);
    if (fallo) avisar(t("No se ha podido cargar el motor de PDF."), "err", fallo);
    if (!enTauri) return;
    const quitar = [];
    (async () => {
      const { invoke } = await import("@tauri-apps/api/core");
      const { listen } = await import("@tauri-apps/api/event");
      const { getCurrentWebview } = await import("@tauri-apps/api/webview");
      const { getCurrentWindow } = await import("@tauri-apps/api/window");
      const iniciales = await invoke("archivos_iniciales");
      let primero;
      try {
        await listos;
        // La ventana sale con el primer PDF ya en pantalla; los demás van llegando.
        // Uno que tarde mucho en abrirse no deja la ventana sin salir.
        primero = iniciales.length ? abrir(iniciales[0]) : null;
        await Promise.race([primero, new Promise((ok) => setTimeout(ok, 600))]);
        await pintado(iniciales.length > 0 && !!activa());
      } finally {
        invoke("mostrar");
        setTimeout(() => document.documentElement.classList.remove("arrancando"), 600);
      }
      await primero;
      for (const r of iniciales.slice(1)) await abrir(r);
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

  // Espera a que lo primero que se va a ver esté pintado: las letras y, si se abre
  // un PDF, su página (como mucho 400 ms: una muy pesada no retrasa la ventana).
  async function pintado(conPagina) {
    const fotograma = () => new Promise((ok) => { requestAnimationFrame(ok); setTimeout(ok, 60); });
    const tope = performance.now() + 400;
    await Promise.race([document.fonts.ready, new Promise((ok) => setTimeout(ok, 300))]);
    const hecha = () => document.querySelector(`.hoja[data-pagina="${activa()?.vista.pagina}"] > img:nth-of-type(2), .hoja .trozo`)?.complete;
    while (conPagina && !hecha() && performance.now() < tope) await fotograma();
    // requestAnimationFrame avisa antes de que el fotograma llegue a la pantalla: el
    // primero se espera con su marca «paint» y al último se le deja un margen.
    while (!performance.getEntriesByName("first-contentful-paint").length && performance.now() < tope) await fotograma();
    await fotograma();
    await new Promise((ok) => setTimeout(ok, 60));
  }

  async function elegirComparar() {
    const { open } = await import("@tauri-apps/plugin-dialog");
    const r = await open({ filters: [{ name: "PDF", extensions: ["pdf"] }] });
    if (r) comparar = r;
  }

  const alternarPanelIzq = () => ((ajustes.panelIzq = !ajustes.panelIzq), guardarAjustes());
  const panel = (id) => ((ajustes.panel = id), guardarAjustes());
  const herramienta = (id) => (id === "firmar" && !ajustes.firma?.trazos?.length ? (firma = true) : (doc.herramienta = id));
  const ponerModo = (m) => ((ajustes.modo = m), guardarAjustes(), m === "leer" && (doc.herramienta = "seleccionar"));

  async function leer(si = !doc.leer) {
    doc.leer = si;
    if (enTauri) {
      const { getCurrentWindow } = await import("@tauri-apps/api/window");
      getCurrentWindow().setFullscreen(si);
    }
  }
  const imprimir = () => p && (imprimiendo = true);
  const irInicio = () => ((doc.activa = -1), (doc.organizar = false));

  // Herramientas recomendadas desde la pantalla de inicio (tras abrir el PDF).
  function desdeInicio(id) {
    if (id === "organizar") doc.organizar = true;
    else if (id === "comentar") ((ajustes.modo = "editar"), herramienta("nota"));
    else if (id === "firmar") ((ajustes.modo = "firmar"), herramienta("firmar"));
    else if (id === "proteger") accion = "proteger";
    else if (id === "ocr") accion = "ocr";
  }

  // Las herramientas de cada modo (panel de la izquierda). Las de «todas» van
  // agrupadas por secciones, como en PdfCraft.
  const H = $derived({
    exportar: { id: "exportar", icono: FileDown, nombre: t("Exportar un PDF"), hacer: () => (accion = "exportar") },
    rellenar: { id: "rellenar", icono: TextCursorInput, nombre: t("Rellenar formulario"), hacer: () => herramienta("seleccionar") },
    firmar: { id: "firmar", icono: Signature, nombre: t("Firmar con tu firma"), atajo: "F", hacer: () => herramienta("firmar") },
    certificado: { id: "certificado", icono: BadgeCheck, nombre: t("Firmar con certificado"), hacer: () => (accion = "firmar") },
    comentar: { id: "nota", icono: MessageSquarePlus, nombre: t("Añadir comentarios"), atajo: "N", hacer: () => herramienta("nota") },
    resaltar: { id: "resaltar", icono: Highlighter, nombre: t("Resaltar texto"), atajo: "H", hacer: () => herramienta("resaltar") },
    tachar: { id: "tachar", icono: Strikethrough, nombre: t("Tachar texto"), atajo: "S", hacer: () => herramienta("tachar") },
    texto: { id: "texto", icono: Type, nombre: t("Añadir texto"), atajo: "T", hacer: () => herramienta("texto") },
    dibujar: { id: "dibujar", icono: PenLine, nombre: t("Dibujar"), atajo: "P", hacer: () => herramienta("dibujar") },
    combinar: { id: "combinar", icono: Combine, nombre: t("Combinar archivos"), hacer: unirPdfs },
    organizar: { id: "organizar", icono: LayoutGrid, nombre: t("Organizar páginas"), atajo: "Ctrl G", hacer: () => (doc.organizar = true) },
    extraer: { id: "extraer", icono: FileOutput, nombre: t("Extraer páginas"), hacer: () => (doc.organizar = true) },
    dividir: { id: "dividir", icono: Scissors, nombre: t("Dividir un PDF"), hacer: () => (accion = "dividir") },
    ocr: { id: "ocr", icono: ScanText, nombre: t("Escanear y OCR"), hacer: () => (accion = "ocr") },
    proteger: { id: "proteger", icono: ShieldCheck, nombre: t("Proteger un PDF"), hacer: () => (accion = "proteger") },
    tachado: { id: "tachar_seguro", icono: Eraser, nombre: t("Tachado seguro"), atajo: "X", hacer: () => herramienta("tachar_seguro") },
    comprimir: { id: "comprimir", icono: Minimize2, nombre: t("Comprimir un PDF"), hacer: () => (accion = "comprimir") },
    medir: { id: "medir", icono: Ruler, nombre: t("Medir"), atajo: "M", hacer: () => herramienta("medir") },
    comparar: { id: "comparar", icono: GitCompare, nombre: t("Comparar archivos"), hacer: elegirComparar },
    presentar: { id: "presentar", icono: Presentation, nombre: t("Presentación"), atajo: "F5", hacer: () => (presentando = true) },
    lectura: { id: "lectura", icono: BookOpen, nombre: t("Modo lectura"), atajo: "F11", hacer: () => leer(true) },
    buscar: { id: "buscar", icono: Search, nombre: t("Buscar en el PDF"), atajo: "Ctrl F", hacer: () => (doc.buscar = true) },
    colores: { id: "colores", icono: Palette, nombre: t("Colores de lectura"), hacer: () => ((ajustes.lectura = { normal: "sepia", sepia: "noche", noche: "gris", gris: "normal" }[ajustes.lectura] ?? "normal"), guardarAjustes()) },
    doble: { id: "doble", icono: Columns2, nombre: t("Dos páginas"), hacer: () => p && (p.vista.modo = p.vista.modo === "doble" ? "continua" : "doble") },
    marcadores: { id: "marcadores", icono: Bookmark, nombre: t("Marcadores"), hacer: () => panel("marcadores") },
    propiedades: { id: "propiedades", icono: Info, nombre: t("Propiedades"), hacer: () => (accion = "propiedades") },
  });
  const sec = (s) => ({ seccion: s });
  const MODOS = $derived({
    todas: {
      titulo: t("Todas las herramientas"),
      lista: [
        H.exportar, H.firmar, H.comentar, H.combinar, H.organizar, H.ocr, H.proteger, H.tachado, H.comprimir, H.certificado,
        H.dividir, H.medir, H.comparar, H.presentar, H.propiedades,
      ],
    },
    leer: { titulo: t("Leer"), lista: [H.buscar, H.marcadores, H.doble, H.colores, H.lectura, H.presentar] },
    editar: {
      titulo: t("Editar"),
      lista: [sec(t("Comentar")), H.comentar, H.resaltar, H.tachar, H.texto, H.dibujar, sec(t("Páginas")), H.organizar, H.marcadores, sec(t("Más")), H.medir, H.tachado, H.propiedades],
    },
    convertir: { titulo: t("Convertir"), lista: [H.exportar, H.comprimir, H.dividir, H.extraer, H.combinar, H.ocr, H.comparar] },
    firmar: { titulo: t("Firmar y proteger"), lista: [H.rellenar, H.firmar, H.certificado, H.proteger, H.tachado] },
  });
  const modo = $derived(MODOS[ajustes.modo] ? ajustes.modo : "todas");

  // Menú «más»: lo que no está en ninguna otra parte.
  function abrirMas(e) {
    if (menu?.de === "mas") return (menu = null);
    const r = e.currentTarget.getBoundingClientRect();
    const o = [
      { texto: t("Abrir PDF"), icono: FolderOpen, atajo: "Ctrl O", accion: pedirArchivo },
      { texto: t("Acciones"), icono: Command, atajo: "Ctrl K", accion: () => (paleta = true) },
    ];
    if (p) {
      o.push(
        { separador: true, texto: t("Guardar como"), icono: Save, atajo: "Ctrl Shift S", accion: () => guardar(p, true) },
        { texto: t("Cerrar pestaña"), icono: X, atajo: "Ctrl W", accion: () => cerrar() },
      );
    }
    o.push({ separador: true, texto: t("Ajustes"), icono: Settings, accion: () => (dialogo = "ajustes") });
    menu = { de: "mas", x: r.right - 230, y: r.bottom + 6, opciones: o, ancho: 230 };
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
    // Con algo encima (diálogo, menú, paleta…) cada cosa gestiona sus teclas.
    if (dialogo || accion || firma || paleta || imprimiendo || presentando || menu || comparar) return;
    const enCampo = e.target.closest("input, textarea, select");
    const k = e.key.toLowerCase();
    if (e.ctrlKey && k === "k") return e.preventDefault(), (paleta = !paleta);
    if (e.ctrlKey && k === "o") return e.preventDefault(), pedirArchivo();
    if (e.key === "F4") return e.preventDefault(), alternarPanelIzq();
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
    if (!e.ctrlKey && !e.altKey && herramientaTecla[k]) return herramienta(herramientaTecla[k]);
    if (e.key === "ArrowRight" || (e.key === "PageDown" && p.vista.ajuste === "pagina")) return e.preventDefault(), irA(p.vista.pagina + (p.vista.modo === "doble" ? 2 : 1));
    if (e.key === "ArrowLeft" || (e.key === "PageUp" && p.vista.ajuste === "pagina")) return e.preventDefault(), irA(p.vista.pagina - (p.vista.modo === "doble" ? 2 : 1));
    if (e.key === "Home" && e.ctrlKey) return e.preventDefault(), irA(0);
    if (e.key === "End" && e.ctrlKey) return e.preventDefault(), irA(n - 1);
  }

  // Acciones para Ctrl K: todas las herramientas y unas cuantas más.
  const acciones = $derived([
    { nombre: t("Abrir PDF"), icono: FolderOpen, atajo: "Ctrl O", hacer: pedirArchivo },
    { nombre: t("Combinar archivos"), icono: Combine, hacer: unirPdfs },
    ...(p
      ? [
          { id: "ir", nombre: t("Página"), icono: FileText, hacer: (x) => irA(x - 1), oculta: true },
          ...Object.values(H).filter((h) => h.id !== "combinar").map((h) => ({ nombre: h.nombre, icono: h.icono, atajo: h.atajo, hacer: h.hacer })),
          { nombre: t("Subrayar"), icono: Underline, atajo: "U", hacer: () => herramienta("subrayar") },
          { nombre: t("Guardar"), icono: Save, atajo: "Ctrl S", hacer: () => guardar(p) },
          { nombre: t("Guardar como"), icono: Save, atajo: "Ctrl Shift S", hacer: () => guardar(p, true) },
          { nombre: t("Imprimir"), icono: Printer, atajo: "Ctrl P", hacer: imprimir },
          { nombre: t("Deshacer"), icono: Undo2, atajo: "Ctrl Z", hacer: () => deshacer(p) },
          { nombre: t("Rehacer"), icono: Redo2, atajo: "Ctrl Y", hacer: () => deshacer(p, true) },
          { nombre: t("Primera página"), icono: FileText, atajo: "Ctrl Inicio", hacer: () => irA(0) },
          { nombre: t("Última página"), icono: FileText, atajo: "Ctrl Fin", hacer: () => irA(n - 1) },
          { nombre: t("Ajustar al ancho"), icono: MoveHorizontal, atajo: "Ctrl 0", hacer: () => (p.vista.ajuste = "ancho") },
          { nombre: t("Página entera"), icono: Maximize, hacer: () => (p.vista.ajuste = "pagina") },
          { nombre: t("Cambiar firma"), icono: PenLine, hacer: () => (firma = true) },
          { nombre: t("Borrar formulario"), icono: Eraser, hacer: () => cambiar(p, "borrar_formulario", {}, { todas: true }) },
          { nombre: t("Cerrar pestaña"), icono: X, atajo: "Ctrl W", hacer: () => cerrar() },
        ]
      : []),
    { nombre: t("Panel de herramientas"), icono: PanelLeft, atajo: "F4", hacer: alternarPanelIzq },
    { nombre: t("Cambiar tema"), icono: ajustes.tema === "dark" ? Sun : Moon, hacer: cambiarTema },
    { nombre: t("Ajustes"), icono: Settings, hacer: () => (dialogo = "ajustes") },
  ]);
</script>

<svelte:window onkeydown={teclas} />

<div class="app" class:leyendo={doc.leer}>
  {#if !doc.leer}
    <!-- Fila 1: inicio, pestañas y abrir; a la derecha ajustes, tema y ventana. -->
    <header class="pestanas-fila" data-tauri-drag-region>
      <button type="button" class="inicio-b" class:activa={!p} title={t("Inicio")} onclick={irInicio}>
        <img src={logo} alt="" draggable="false" />
      </button>
      <div class="pestanas" data-tauri-drag-region>
        {#each doc.pestanas as x, i (x.id)}
          <div class="pestana" class:activa={i === doc.activa} title={x.ruta}>
            <button type="button" class="nombre" onclick={() => ((doc.activa = i), (doc.organizar = false))} onauxclick={(e) => e.button === 1 && cerrar(i)}>
              <FileText size={14} strokeWidth={1.75} />
              <span class="txt">{x.nombre}</span>
              {#if x.estado.sucio}<span class="punto" title={t("Sin guardar")}></span>{/if}
            </button>
            <button type="button" class="x" title={t("Cerrar pestaña (Ctrl W)")} onclick={() => cerrar(i)}><X size={12} strokeWidth={2} /></button>
          </div>
        {/each}
      </div>
      <div class="grupo">
        <button type="button" class="ico" title={t("Ajustes")} onclick={() => (dialogo = "ajustes")}><Settings size={16} strokeWidth={1.75} /></button>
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

    <!-- Fila 2: menú, modos, buscador de acciones y lo del documento. -->
    <div class="barra">
      <!-- «Menú» y los modos solo tienen sentido con un PDF abierto (cambian el panel de herramientas). -->
      {#if p}
      <button type="button" class="menu-b" class:activo={ajustes.panelIzq} onclick={alternarPanelIzq} title={t("Panel de herramientas (F4)")}>
        <PanelLeft size={16} strokeWidth={1.75} />{t("Menú")}
      </button>
      <span class="modos">
      <Segmentado
        etiqueta={t("Modo")}
        opciones={[
          { valor: "todas", etiqueta: t("Todas") },
          { valor: "leer", etiqueta: t("Leer") },
          { valor: "editar", etiqueta: t("Editar") },
          { valor: "convertir", etiqueta: t("Convertir") },
          { valor: "firmar", etiqueta: t("Firmar") },
        ]}
        valor={modo}
        onelegir={ponerModo}
        alto={28}
      />
      </span>
      {/if}
      <span class="hueco"></span>
      <button type="button" class="buscador" onclick={() => (paleta = true)}>
        <Search size={15} strokeWidth={1.9} /><span>{t("Buscar herramientas y acciones")}</span><kbd>Ctrl K</kbd>
      </button>
      {#if p}
        <span class="grupo">
          <button type="button" class="ico" title={t("Deshacer (Ctrl Z)")} disabled={!p.estado.deshacer} onclick={() => deshacer(p)}><Undo2 size={16} strokeWidth={1.75} /></button>
          <button type="button" class="ico" title={t("Rehacer (Ctrl Y)")} disabled={!p.estado.rehacer} onclick={() => deshacer(p, true)}><Redo2 size={16} strokeWidth={1.75} /></button>
          <span class="sep"></span>
          <button type="button" class="ico" title={t("Propiedades")} onclick={() => (accion = "propiedades")}><Info size={16} strokeWidth={1.75} /></button>
          <button type="button" class="ico" class:sucio={p.estado.sucio} title={t("Guardar (Ctrl S)")} onclick={() => guardar(p)} disabled={!p.estado.sucio}><Save size={16} strokeWidth={1.75} /></button>
          <button type="button" class="ico" title={t("Imprimir (Ctrl P)")} onclick={imprimir}><Printer size={16} strokeWidth={1.75} /></button>
        </span>
      {/if}
      <button type="button" class="ico" class:activo={menu?.de === "mas"} title={t("Más")} onclick={abrirMas}><Ellipsis size={17} strokeWidth={1.75} /></button>
    </div>
  {/if}

  <main>
    {#if p}
      {#if ajustes.panelIzq && !doc.leer}
        <div class="envoltura" transition:desliza>
        <PanelHerramientas
          titulo={MODOS[modo].titulo}
          herramientas={MODOS[modo].lista}
          activa={doc.organizar ? "organizar" : doc.herramienta}
          oncerrar={alternarPanelIzq}
        />
        </div>
      {/if}
      <div class="centro">
        {#if doc.organizar}
          {#key p.id}<Organizar {p} />{/key}
        {:else}
          {#key p.id}<Visor {p} bind:this={visor} onfirma={() => (firma = true)} onmenu={menuPagina} />{/key}
          {#if !doc.leer}<Herramientas {p} onfirma={() => (firma = true)} completa={modo !== "leer"} />{/if}
          {#if comparar}<Comparar {p} ruta={comparar} oncerrar={() => (comparar = null)} />{/if}
          {#if doc.buscar && !doc.leer}<Buscar {p} />{/if}
        {/if}
        {#if doc.leer}
          <div class="salir-leer flotante">
            <span class="num">{etiqueta} / {n}</span>
            <button type="button" class="boton" onclick={() => leer(false)}>Esc</button>
          </div>
        {/if}
      </div>
      {#if !doc.leer}
        {#if ajustes.panel}<div class="envoltura" transition:desliza><Lateral {p} /></div>{/if}
        <Riel {p} />
      {/if}
    {:else}
      <Inicio onherramienta={desdeInicio} />
    {/if}
    {#if arrastrando}<div class="soltar"><span>{t("Suelta para abrir")}</span></div>{/if}
    <Avisos />
    <Actualizacion />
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

  /* Fila 1: pestañas sobre el fondo de la barra lateral, como el título de PdfCraft. */
  .pestanas-fila {
    height: 44px; flex: none; display: flex; align-items: center; gap: 6px; padding-left: 8px;
    background: var(--side); position: relative; z-index: 5;
  }
  .inicio-b {
    width: 34px; height: 34px; flex: none; padding: 0; border: 0; border-radius: 10px; background: transparent;
    display: grid; place-items: center; transition: background-color .15s;
  }
  .inicio-b img { width: 24px; height: 24px; display: block; pointer-events: none; }
  .inicio-b:hover, .inicio-b.activa { background: var(--chip); }
  .pestanas { flex: 1; min-width: 60px; height: 100%; display: flex; align-items: center; gap: 4px; overflow-x: auto; scrollbar-width: none; }
  .pestana {
    display: flex; align-items: center; height: 32px; max-width: 240px; min-width: 0; border-radius: 10px; padding-right: 3px;
    transition: background-color .15s; flex: 0 1 auto; color: var(--ink2);
  }
  .pestana:hover { background: var(--hov); }
  .pestana.activa { background: var(--win); color: var(--ink); box-shadow: var(--pastilla); }
  .pestana .nombre { min-width: 0; display: flex; align-items: center; gap: 8px; height: 100%; padding: 0 6px 0 12px; border: 0; background: none; color: inherit; font-size: var(--fs-small); }
  .pestana.activa .nombre { font-weight: 600; }
  .pestana .txt { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .punto { width: 6px; height: 6px; border-radius: 50%; background: var(--ink2); flex: none; }
  .x { width: 22px; height: 22px; flex: none; border: 0; border-radius: 999px; background: none; color: var(--ink3); display: grid; place-items: center; padding: 0; opacity: 0; transition: opacity .15s, background-color .15s; }
  .pestana:hover .x, .pestana.activa .x { opacity: 1; }
  .x:hover { background: var(--line2); color: var(--ink); }
  .grupo { display: flex; align-items: center; gap: 4px; }

  /* Fila 2: barra del documento. */
  .barra {
    height: 48px; flex: none; display: flex; align-items: center; gap: 10px; padding: 0 10px 0 10px;
    background: var(--win); border-bottom: 1px solid var(--line); position: relative; z-index: 4;
  }
  .menu-b {
    height: 30px; display: inline-flex; align-items: center; gap: 8px; padding: 0 12px 0 10px; border: 0; border-radius: 999px;
    background: transparent; color: var(--ink2); font: 600 var(--fs-small) var(--sans); transition: background-color .15s, color .15s;
  }
  .menu-b:hover { background: var(--hov); color: var(--ink); }
  .menu-b.activo { background: var(--chip); color: var(--ink); }
  .hueco { flex: 1; }
  .modos { flex: none; display: flex; }
  .buscador {
    width: 290px; height: 32px; display: flex; align-items: center; gap: 9px; padding: 0 10px 0 12px; border: 0; border-radius: 999px;
    background: var(--field); color: var(--ink3); box-shadow: 0 0 0 1px var(--line2); font: 500 var(--fs-small) var(--sans); text-align: left;
    transition: box-shadow .15s;
  }
  .buscador:hover { box-shadow: 0 0 0 1px var(--ink3); }
  .buscador span { flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .buscador kbd { font: 500 var(--fs-meta) var(--mono); color: var(--ink3); }
  .ico.sucio { color: var(--ink); background: var(--chip); }

  main { flex: 1; min-height: 0; display: flex; position: relative; }
  .envoltura { flex: none; display: flex; min-height: 0; overflow: hidden; }
  .centro { flex: 1; min-width: 0; display: flex; position: relative; }
  .soltar {
    position: absolute; inset: 10px; border: 2px dashed var(--ink3); border-radius: 14px; display: grid; place-items: center;
    background: color-mix(in srgb, var(--win) 75%, transparent); pointer-events: none; animation: tf-fade .15s; z-index: 30;
  }
  .soltar span { font: 400 28px var(--mano); }
  .salir-leer { position: absolute; bottom: 16px; right: 22px; display: flex; align-items: center; gap: 10px; padding: 5px 5px 5px 12px; font-size: var(--fs-small); color: var(--ink2); opacity: .2; transition: opacity .2s; }
  .salir-leer:hover { opacity: 1; }
  :global(.gira) { animation: girar 0.9s linear infinite; }
  @keyframes girar { to { rotate: 360deg; } }

  @media (max-width: 1180px) {
    .buscador { width: 40px; padding: 0; justify-content: center; }
    .buscador span, .buscador kbd { display: none; }
  }
</style>
