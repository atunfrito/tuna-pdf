<script>
  // El visor: scroll continuo o a dos páginas. Solo existen en el DOM las páginas
  // cerca de la pantalla (las posiciones salen de las medidas que da Rust), así
  // que un PDF de 3000 páginas cuesta lo mismo que uno de 3. Aquí también vive
  // todo lo que se hace con el ratón: seleccionar, anotar, dibujar, enlaces.
  import Pagina from "./Pagina.svelte";
  import { doc, ponerZoom, ZOOM_MIN, ZOOM_MAX, textoDe, enlacesDe, anotar, borrarAnotacion, avisar, invocar, recordarPagina, cambiar, urlPagina } from "../lib/pdf.svelte.js";
  import Campos from "./Campos.svelte";
  import { ajustes, colorDe } from "../lib/ajustes.svelte.js";
  import { caracterEn, rectsDe, palabra, linea, textoEntre, hayTexto } from "../lib/seleccion.js";
  import { t } from "../lib/i18n.svelte.js";

  let { p, onfirma, onmenu } = $props();

  const HUECO = 14;
  const MARGEN = 28;
  // A la izquierda queda sitio para la paleta flotante de herramientas.
  const PALETA = 60;
  const PT = 96 / 72; // px de CSS por punto al 100 %

  let caja = $state();
  let ancho = $state(0);
  let alto = $state(0);
  let arriba = $state(0);
  let izq = $state(0);
  let dpr = $state(window.devicePixelRatio || 1);
  let espacio = $state(false); // Espacio pulsado: mano temporal

  const v = $derived(p.vista);
  const paginas = $derived(p.paginas);
  const esc = $derived(v.zoom * PT);

  // Filas: una página por fila, o dos (la primera sola, como un libro).
  const filas = $derived.by(() => {
    const f = [];
    if (v.modo === "doble") {
      f.push([0]);
      for (let i = 1; i < paginas.length; i += 2) f.push(i + 1 < paginas.length ? [i, i + 1] : [i]);
    } else for (let i = 0; i < paginas.length; i++) f.push([i]);
    return f;
  });
  const anchoFila = (fila) => fila.reduce((s, i) => s + paginas[i].w, 0) * esc + (fila.length - 1) * HUECO;
  const altoFila = (fila) => Math.max(...fila.map((i) => paginas[i].h)) * esc;
  const maxAncho = $derived(Math.max(1, ...filas.map(anchoFila)));
  const anchoTotal = $derived(Math.max(ancho, maxAncho + MARGEN * 2 + PALETA));

  // Posición de cada página y de cada fila.
  const geo = $derived.by(() => {
    const pos = new Array(paginas.length);
    const topsFila = [];
    const filaDe = new Array(paginas.length);
    let y = MARGEN;
    filas.forEach((fila, k) => {
      topsFila.push(y);
      const h = altoFila(fila);
      let x = PALETA + (anchoTotal - PALETA - anchoFila(fila)) / 2;
      for (const i of fila) {
        const w = paginas[i].w * esc, hp = paginas[i].h * esc;
        pos[i] = { x, y: y + (h - hp) / 2, w, h: hp };
        filaDe[i] = k;
        x += w + HUECO;
      }
      y += h + HUECO;
    });
    return { pos, topsFila, filaDe, total: y - HUECO + MARGEN };
  });

  function filaEn(y) {
    const t = geo.topsFila;
    let lo = 0, hi = t.length - 1;
    while (lo < hi) {
      const m = (lo + hi + 1) >> 1;
      if (t[m] <= y) lo = m;
      else hi = m - 1;
    }
    return lo;
  }

  const visibles = $derived.by(() => {
    if (!filas.length) return [];
    const a = filaEn(arriba - alto * 0.5), b = filaEn(arriba + alto * 1.5);
    const out = [];
    for (let k = a; k <= b; k++) out.push(...filas[k]);
    return out;
  });

  // Escala de las imágenes nítidas: se espera a que el zoom se quede quieto.
  let escalaImg = $state(0);
  let espera;
  $effect(() => {
    const objetivo = esc * dpr;
    clearTimeout(espera);
    espera = setTimeout(() => (escalaImg = objetivo), escalaImg ? 140 : 0);
    return () => clearTimeout(espera);
  });

  // Ajustes automáticos de zoom.
  const clampZ = (z) => Math.max(ZOOM_MIN, Math.min(ZOOM_MAX, z));
  $effect(() => {
    if (!paginas.length || !ancho) return;
    const anchoPt = Math.max(...filas.map((f) => f.reduce((s, i) => s + paginas[i].w, 0) + (f.length - 1) * HUECO / PT));
    if (v.ajuste === "ancho") v.zoom = clampZ((ancho - MARGEN * 2 - PALETA - 14) / (anchoPt * PT));
    else if (v.ajuste === "pagina") {
      const f = filas[geo.filaDe?.[v.pagina] ?? 0] ?? filas[0];
      const w = f.reduce((s, i) => s + paginas[i].w, 0) + (f.length - 1) * HUECO / PT;
      const h = Math.max(...f.map((i) => paginas[i].h));
      v.zoom = clampZ(Math.min((ancho - MARGEN * 2 - PALETA) / (w * PT), (alto - MARGEN * 2) / (h * PT)));
    }
  });

  // Al volver al visor (de Organizar, de otra pestaña) se sigue en la misma página:
  // hasta que se haya hecho ese salto no se recalcula la página actual.
  let listo = !(v.pagina > 0);
  if (!listo && !v.irA) v.irA = { pagina: v.pagina };

  // Página actual: la que cruza el centro de la pantalla.
  $effect(() => {
    if (!filas.length || !listo) return;
    const f = filas[filaEn(arriba + alto / 2)];
    if (f && !f.includes(v.pagina)) v.pagina = f[0];
  });
  let recordar;
  $effect(() => {
    v.pagina;
    clearTimeout(recordar);
    recordar = setTimeout(() => recordarPagina(p), 1500);
  });

  // Saltos pedidos desde fuera (miniaturas, marcadores, búsqueda, teclado).
  $effect(() => {
    const salto = v.irA;
    if (!salto || !caja || !ancho || !geo.pos[salto.pagina]) return;
    v.irA = null;
    listo = true;
    const g = geo.pos[salto.pagina];
    let top = salto.y != null ? g.y + salto.y * esc - alto / 3 : geo.topsFila[geo.filaDe[salto.pagina]] - (v.ajuste === "pagina" ? MARGEN : 12);
    // Si el resultado ya se ve, no se mueve.
    if (salto.suave && salto.y != null && g.y + salto.y * esc > caja.scrollTop + 40 && g.y + salto.y * esc < caja.scrollTop + alto - 60) return;
    caja.scrollTo({ top, behavior: salto.suave ? "smooth" : "instant" });
    v.pagina = salto.pagina;
  });

  // Zoom con Ctrl + rueda, fijo en el punto del ratón.
  function rueda(e) {
    if (!e.ctrlKey) return;
    e.preventDefault();
    const r = caja.getBoundingClientRect();
    const my = e.clientY - r.top, mx = e.clientX - r.left;
    const yDoc = caja.scrollTop + my;
    const k = filaEn(yDoc);
    const frac = (yDoc - geo.topsFila[k]) / altoFila(filas[k]);
    const fx = (caja.scrollLeft + mx) / anchoTotal;
    ponerZoom(v.zoom * Math.exp(-e.deltaY * 0.0022));
    requestAnimationFrame(() => {
      caja.scrollTop = geo.topsFila[k] + frac * altoFila(filas[k]) - my;
      caja.scrollLeft = fx * anchoTotal - mx;
    });
  }

  $effect(() => {
    const m = matchMedia(`(resolution: ${dpr}dppx)`);
    const cambio = () => (dpr = window.devicePixelRatio || 1);
    m.addEventListener("change", cambio);
    return () => m.removeEventListener("change", cambio);
  });

  // ---- Enlaces de las páginas visibles ---------------------------------------
  let enlaces = $state({});
  $effect(() => {
    const rev = p.revDoc;
    for (const i of visibles) {
      const clave = `${rev}:${i}:${p.rev[i]}`;
      if (enlaces[i]?.clave === clave) continue;
      enlacesDe(p, i).then((l) => (enlaces[i] = { clave, l }));
    }
  });

  // ---- Campos de formulario y anotaciones que se pueden mover -----------------
  let campos = $state({});
  let anots = $state({});
  $effect(() => {
    const ver = `${p.revDoc}:${p.version}`;
    for (const i of visibles) {
      const clave = `${ver}:${p.rev[i]}`;
      if (campos[i]?.clave !== clave) invocar("campos", { id: p.id, p: i }).then((l) => (campos[i] = { clave, l })).catch(() => {});
      if (anots[i]?.clave !== clave) invocar("comentarios", { id: p.id, p: i }).then((l) => (anots[i] = { clave, l: l.filter((a) => a.movible) })).catch(() => {});
    }
  });

  // ---- Búsqueda: resultados por página --------------------------------------
  const resultados = $derived.by(() => {
    const out = {};
    p.busqueda.resultados.forEach((r, indice) => (out[r.pagina] ??= []).push({ ...r, indice }));
    return out;
  });

  // ---- Selección de texto ----------------------------------------------------
  let selRects = $state({});
  const orden = (a, b) => (a.p < b.p || (a.p === b.p && a.i <= b.i) ? [a, b] : [b, a]);

  $effect(() => {
    const s = p.seleccion;
    if (!s) return void (selRects = {});
    const [a, b] = orden(s.a, s.b);
    let vivo = true;
    (async () => {
      const out = {};
      for (let i = a.p; i <= b.p; i++) {
        if (!visibles.includes(i) && i !== a.p && i !== b.p) continue;
        const tx = await textoDe(p, i);
        out[i] = rectsDe(tx, i === a.p ? a.i : 0, i === b.p ? b.i : tx.t.length);
      }
      if (vivo) selRects = out;
    })();
    return () => (vivo = false);
  });

  export async function textoSeleccionado() {
    const s = p.seleccion;
    if (!s) return "";
    const [a, b] = orden(s.a, s.b);
    const partes = [];
    for (let i = a.p; i <= b.p; i++) {
      const tx = await textoDe(p, i);
      partes.push(textoEntre(tx, i === a.p ? a.i : 0, i === b.p ? b.i : tx.t.length));
    }
    return partes.join("\n");
  }

  export async function copiar() {
    const texto = await textoSeleccionado();
    if (!texto) return false;
    await navigator.clipboard.writeText(texto);
    avisar(t("Copiado"));
    return true;
  }

  /** Resaltar, subrayar o tachar lo seleccionado (desde el clic derecho). */
  export async function marcarSeleccion(tipo) {
    const s = p.seleccion;
    if (!s) return;
    const [x, y] = orden(s.a, s.b);
    for (let i = x.p; i <= y.p; i++) {
      const tx = await textoDe(p, i);
      const rects = rectsDe(tx, i === x.p ? x.i : 0, i === y.p ? y.i : tx.t.length);
      if (rects.length) await anotar(p, i, { k: "marca", tipo, rects, color: colorDe(tipo) });
    }
    p.seleccion = null;
  }

  export async function seleccionarTodo() {
    const n = paginas.length - 1;
    const tx = await textoDe(p, v.pagina);
    p.seleccion = { a: { p: v.pagina, i: 0 }, b: { p: v.pagina, i: tx.t.length } };
    void n;
  }

  // ---- Ratón -----------------------------------------------------------------
  let lienzo = $state();
  let arrastre = null;
  let trazo = $state(null); // dibujo o forma en curso: { p, puntos } en puntos de vista
  let editor = $state(null); // { tipo: nota|texto, p, x, y, texto }
  let campoEditor = $state();
  $effect(() => {
    if (editor && campoEditor) requestAnimationFrame(() => campoEditor?.focus());
  });
  let cursor = $state("");
  let movido = $state(null); // anotación que se arrastra: { pg, i, dx, dy }

  function empezarMover(e, pg, a) {
    if (e.button !== 0 || herr !== "seleccionar") return;
    e.stopPropagation();
    arrastre = { tipo: "mover", pg, i: a.i, x: e.clientX, y: e.clientY, dx: 0, dy: 0 };
    movido = { ...arrastre };
    capturar(e);
  }

  /** Medida en mm, cm o m (y áreas) con la escala del plano. */
  const MM = 25.4 / 72;
  const num = (v, d) => v.toLocaleString(ajustes.idioma, { maximumFractionDigits: d });
  function textoMedida(m) {
    const k = MM * (ajustes.escala || 1);
    const [x0, y0] = m.a, [x1, y1] = m.b;
    if (m.caja) {
      const a = Math.abs(x1 - x0) * Math.abs(y1 - y0) * k * k;
      return a >= 1e6 ? `${num(a / 1e6, 3)} m²` : `${num(a / 100, 1)} cm²`;
    }
    const d = Math.hypot(x1 - x0, y1 - y0) * k;
    return d >= 1000 ? `${num(d / 1000, 3)} m` : d >= 100 ? `${num(d / 10, 1)} cm` : `${num(d, 1)} mm`;
  }

  /** Página y punto (en puntos de vista) bajo el ratón. */
  function enPagina(e, soloDentro = true) {
    const r = lienzo.getBoundingClientRect();
    const lx = e.clientX - r.left, ly = e.clientY - r.top;
    for (const i of visibles) {
      const g = geo.pos[i];
      const dentro = lx >= g.x && lx <= g.x + g.w && ly >= g.y && ly <= g.y + g.h;
      if (dentro || !soloDentro) {
        if (!dentro && (ly < g.y - HUECO || ly > g.y + g.h + HUECO)) continue;
        return { i, x: Math.max(0, Math.min(paginas[i].w, (lx - g.x) / esc)), y: Math.max(0, Math.min(paginas[i].h, (ly - g.y) / esc)), dentro };
      }
    }
    return null;
  }

  const herr = $derived(espacio ? "mano" : doc.herramienta);
  const deTexto = $derived(["seleccionar", "resaltar", "subrayar", "tachar"].includes(herr));

  async function abajo(e) {
    if (e.button === 1 || herr === "mano") {
      e.preventDefault();
      arrastre = { tipo: "mano", x: e.clientX, y: e.clientY, st: caja.scrollTop, sl: caja.scrollLeft };
      cursor = "grabbing";
      return capturar(e);
    }
    if (e.button !== 0) return;
    if (editor) return void cerrarEditor(true);
    const h = enPagina(e);
    // Enlaces (con la herramienta de seleccionar).
    const enl = e.target.closest?.("[data-enlace]");
    if (enl && herr === "seleccionar") {
      const l = JSON.parse(enl.dataset.enlace);
      arrastre = { tipo: "enlace", l, x: e.clientX, y: e.clientY };
      return;
    }
    if (!h) {
      p.seleccion = null;
      return;
    }
    if (deTexto) {
      const tx = await textoDe(p, h.i);
      const c = caracterEn(tx, h.x, h.y);
      if (!c) return void (p.seleccion = null);
      const idx = c.i + c.lado;
      if (e.detail === 2 || e.detail === 3) {
        const [a, b] = e.detail === 2 ? palabra(tx, c.i) : linea(tx, c.i);
        p.seleccion = { a: { p: h.i, i: a }, b: { p: h.i, i: b } };
        arrastre = { tipo: "texto" };
      } else if (e.shiftKey && p.seleccion) {
        p.seleccion = { a: p.seleccion.a, b: { p: h.i, i: idx } };
        arrastre = { tipo: "texto" };
      } else {
        p.seleccion = { a: { p: h.i, i: idx }, b: { p: h.i, i: idx } };
        arrastre = { tipo: "texto" };
      }
      return capturar(e);
    }
    if (herr === "dibujar") {
      trazo = { p: h.i, puntos: [[h.x, h.y]] };
      arrastre = { tipo: "dibujo" };
      return capturar(e);
    }
    if (herr === "forma") {
      trazo = { p: h.i, desde: [h.x, h.y], hasta: [h.x, h.y], puntos: [] };
      arrastre = { tipo: "forma" };
      return capturar(e);
    }
    if (herr === "tachar_seguro" || herr === "medir") {
      trazo = { p: h.i, desde: [h.x, h.y], hasta: [h.x, h.y], caja: herr === "tachar_seguro" || e.shiftKey };
      arrastre = { tipo: herr };
      return capturar(e);
    }
    if (herr === "goma") return borrarAnotacion(p, h.i, h.x, h.y);
    if (herr === "nota" || herr === "texto") {
      e.preventDefault(); // que el foco no se vaya al visor
      editor = { tipo: herr, p: h.i, x: h.x, y: h.y, texto: "" };
      return;
    }
    if (herr === "firmar") {
      if (!ajustes.firma?.trazos?.length) return onfirma?.();
      return ponerFirma(h);
    }
  }

  function capturar(e) {
    lienzo.setPointerCapture?.(e.pointerId);
  }

  let pendiente = null;
  async function mover(e) {
    if (!arrastre) {
      // Cursor según lo que hay debajo.
      if (herr === "mano") cursor = "grab";
      else if (herr === "seleccionar" && e.target.closest?.("[data-enlace]")) cursor = "pointer";
      else if (deTexto) {
        const h = enPagina(e);
        const tx = h && p.textos.has(h.i) ? await p.textos.get(h.i) : null;
        if (h && !tx) textoDe(p, h.i);
        cursor = tx && hayTexto(tx, h.x, h.y) ? "text" : "default";
      } else if (["dibujar", "forma", "nota", "texto", "firmar", "tachar_seguro", "medir"].includes(herr)) cursor = "crosshair";
      else if (herr === "goma") cursor = "cell";
      return;
    }
    if (arrastre.tipo === "mano") {
      caja.scrollTop = arrastre.st - (e.clientY - arrastre.y);
      caja.scrollLeft = arrastre.sl - (e.clientX - arrastre.x);
      return;
    }
    if (arrastre.tipo === "texto") {
      if (pendiente) return;
      pendiente = requestAnimationFrame(() => (pendiente = null));
      const h = enPagina(e, false);
      if (!h) return;
      const tx = await textoDe(p, h.i);
      const c = caracterEn(tx, h.x, h.y);
      if (c && p.seleccion) p.seleccion = { a: p.seleccion.a, b: { p: h.i, i: c.i + c.lado } };
      autoscroll(e);
      return;
    }
    if (arrastre.tipo === "mover") {
      arrastre.dx = (e.clientX - arrastre.x) / esc;
      arrastre.dy = (e.clientY - arrastre.y) / esc;
      movido = { ...arrastre };
      return;
    }
    if (["dibujo", "forma", "tachar_seguro", "medir"].includes(arrastre.tipo)) {
      const g = geo.pos[trazo.p];
      const r = lienzo.getBoundingClientRect();
      const x = Math.max(0, Math.min(paginas[trazo.p].w, (e.clientX - r.left - g.x) / esc));
      const y = Math.max(0, Math.min(paginas[trazo.p].h, (e.clientY - r.top - g.y) / esc));
      if (arrastre.tipo === "tachar_seguro" || arrastre.tipo === "medir") {
        trazo.hasta = [x, y];
        trazo.caja = arrastre.tipo === "tachar_seguro" || e.shiftKey;
      } else if (arrastre.tipo === "dibujo") {
        const u = trazo.puntos.at(-1);
        if (Math.hypot(x - u[0], y - u[1]) * esc > 1.5) trazo.puntos.push([x, y]);
      } else {
        trazo.hasta = [x, y];
        trazo.puntos = forma(ajustes.forma, trazo.desde, trazo.hasta, e.shiftKey);
      }
    }
  }

  function autoscroll(e) {
    const r = caja.getBoundingClientRect();
    if (e.clientY < r.top + 30) caja.scrollTop -= 18;
    else if (e.clientY > r.bottom - 30) caja.scrollTop += 18;
  }

  async function arriba_(e) {
    const a = arrastre;
    arrastre = null;
    if (!a) return;
    if (a.tipo === "mano") return void (cursor = herr === "mano" ? "grab" : "");
    if (a.tipo === "enlace") {
      if (Math.hypot(e.clientX - a.x, e.clientY - a.y) > 4) return;
      if (a.l.p != null) v.irA = { pagina: a.l.p };
      else if (a.l.url) abrirEnlace(a.l.url);
      return;
    }
    if (a.tipo === "texto") {
      const s = p.seleccion;
      if (s && s.a.p === s.b.p && s.a.i === s.b.i) return void (p.seleccion = null);
      if (s && ["resaltar", "subrayar", "tachar"].includes(herr)) {
        const [x, y] = orden(s.a, s.b);
        for (let i = x.p; i <= y.p; i++) {
          const tx = await textoDe(p, i);
          const rects = rectsDe(tx, i === x.p ? x.i : 0, i === y.p ? y.i : tx.t.length);
          if (rects.length) await anotar(p, i, { k: "marca", tipo: herr, rects, color: colorDe(herr) });
        }
        p.seleccion = null;
      }
      return;
    }
    if (a.tipo === "mover") {
      movido = null;
      if (Math.abs(a.dx ?? 0) + Math.abs(a.dy ?? 0) > 0.5) {
        await cambiar(p, "mover_anotacion", { p: a.pg, i: a.i, dx: a.dx, dy: a.dy }, { pagina: a.pg });
      }
      return;
    }
    if (a.tipo === "tachar_seguro" || a.tipo === "medir") {
      const tr = trazo;
      trazo = null;
      const [x0, y0] = tr.desde, [x1, y1] = tr.hasta;
      if (Math.hypot(x1 - x0, y1 - y0) < 2) return;
      if (a.tipo === "tachar_seguro") {
        const r = [Math.min(x0, x1), Math.min(y0, y1), Math.max(x0, x1), Math.max(y0, y1)];
        p.tachones = { ...p.tachones, [tr.p]: [...(p.tachones[tr.p] ?? []), r] };
      } else p.medidas = [...p.medidas, { p: tr.p, a: tr.desde, b: tr.hasta, caja: tr.caja }];
      return;
    }
    if (a.tipo === "dibujo" || a.tipo === "forma") {
      const tr = trazo;
      trazo = null;
      const lineas = a.tipo === "dibujo" ? [simplificar(tr.puntos, 0.6 / Math.max(0.5, v.zoom))] : tr.puntos;
      if (!lineas.length || lineas[0].length < 2) return;
      await anotar(p, tr.p, { k: "trazos", trazos: lineas, color: colorDe(a.tipo === "dibujo" ? "dibujar" : "forma"), grosor: ajustes.grosor, caja: cajaDe(lineas, ajustes.grosor) });
    }
  }


  function cajaDe(lineas, g) {
    let c = [Infinity, Infinity, -Infinity, -Infinity];
    for (const l of lineas) for (const [x, y] of l) c = [Math.min(c[0], x), Math.min(c[1], y), Math.max(c[2], x), Math.max(c[3], y)];
    return [c[0] - g, c[1] - g, c[2] + g, c[3] + g];
  }

  // Quita puntos casi en línea recta (Ramer–Douglas–Peucker).
  function simplificar(pts, tol) {
    if (pts.length < 3) return pts;
    const [a, b] = [pts[0], pts.at(-1)];
    let max = 0, k = 0;
    for (let i = 1; i < pts.length - 1; i++) {
      const d = distLinea(pts[i], a, b);
      if (d > max) (max = d), (k = i);
    }
    if (max <= tol) return [a, b];
    return [...simplificar(pts.slice(0, k + 1), tol).slice(0, -1), ...simplificar(pts.slice(k), tol)];
  }
  function distLinea([x, y], [x1, y1], [x2, y2]) {
    const dx = x2 - x1, dy = y2 - y1, l = Math.hypot(dx, dy);
    return l ? Math.abs(dy * x - dx * y + x2 * y1 - y2 * x1) / l : Math.hypot(x - x1, y - y1);
  }

  function forma(tipo, [x0, y0], [x1, y1], cuadrar) {
    if (cuadrar && tipo !== "flecha" && tipo !== "linea") {
      const d = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0));
      x1 = x0 + Math.sign(x1 - x0 || 1) * d;
      y1 = y0 + Math.sign(y1 - y0 || 1) * d;
    }
    if (tipo === "rect") return [[[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]]];
    if (tipo === "circulo") {
      const cx = (x0 + x1) / 2, cy = (y0 + y1) / 2, rx = Math.abs(x1 - x0) / 2, ry = Math.abs(y1 - y0) / 2;
      return [Array.from({ length: 49 }, (_, k) => [cx + rx * Math.cos((k / 48) * 2 * Math.PI), cy + ry * Math.sin((k / 48) * 2 * Math.PI)])];
    }
    const linea = [[x0, y0], [x1, y1]];
    if (tipo === "linea") return [linea];
    const ang = Math.atan2(y1 - y0, x1 - x0), l = Math.min(14, Math.hypot(x1 - x0, y1 - y0) / 2);
    const punta = (s) => [x1 - l * Math.cos(ang + s * 0.45), y1 - l * Math.sin(ang + s * 0.45)];
    return [linea, [punta(1), [x1, y1], punta(-1)]];
  }

  async function ponerFirma(h) {
    const f = ajustes.firma;
    const ancho = 150, altoF = ancho * f.proporcion;
    const x0 = Math.min(Math.max(0, h.x - ancho / 2), paginas[h.i].w - ancho), y0 = Math.min(Math.max(0, h.y - altoF / 2), paginas[h.i].h - altoF);
    const trazos = f.trazos.map((l) => l.map(([x, y]) => [x0 + x * ancho, y0 + y * ancho]));
    await anotar(p, h.i, { k: "trazos", trazos, color: "#1b1a19", grosor: 1.4, caja: cajaDe(trazos, 2) });
    doc.herramienta = "seleccionar";
  }

  // Un enlace de un PDF puede llevar a cualquier sitio: se enseña antes de abrirlo.
  async function abrirEnlace(url) {
    const { ask } = await import("@tauri-apps/plugin-dialog");
    const si = await ask(`${t("Este PDF quiere abrir:")}\n\n${url}`, { title: "tuna-pdf", kind: "warning", okLabel: t("Abrir"), cancelLabel: t("Cancelar") });
    if (si) invocar("abrir_url", { url }).catch((e) => avisar(String(e), "err"));
  }

  async function cerrarEditor(guardar) {
    const ed = editor;
    editor = null;
    if (!guardar || !ed?.texto.trim()) return;
    if (ed.tipo === "nota") await anotar(p, ed.p, { k: "nota", x: ed.x, y: ed.y, texto: ed.texto.trim(), color: colorDe("nota") });
    else await anotar(p, ed.p, { k: "texto", x: ed.x, y: ed.y - 12, texto: ed.texto.replace(/\s+$/, ""), tam: 12, color: colorDe("texto") });
  }

  function teclas(e) {
    if (e.target.closest("input, textarea")) return;
    if (e.code === "Space" && !espacio && herr !== "mano") {
      espacio = true;
      cursor = "grab";
      e.preventDefault();
    }
  }
  function sueltaTecla(e) {
    if (e.code === "Space") {
      espacio = false;
      cursor = "";
    }
  }

  const g = (i) => geo.pos[i];
  const visibleEn = (i) => {
    const q = geo.pos[i];
    return [Math.max(0, izq - q.x), Math.max(0, arriba - q.y), Math.min(q.w, izq + ancho - q.x), Math.min(q.h, arriba + alto - q.y)];
  };
</script>

<svelte:window onkeydown={teclas} onkeyup={sueltaTecla} />

{#snippet medida(m, q, i)}
  <svg class="trazo" style="left:{q.x}px; top:{q.y}px; width:{q.w}px; height:{q.h}px" viewBox="0 0 {paginas[i].w} {paginas[i].h}">
    {#if m.caja}
      <rect class="medida" x={Math.min(m.a[0], m.b[0])} y={Math.min(m.a[1], m.b[1])} width={Math.abs(m.b[0] - m.a[0])} height={Math.abs(m.b[1] - m.a[1])} />
    {:else}
      <line class="medida" x1={m.a[0]} y1={m.a[1]} x2={m.b[0]} y2={m.b[1]} />
    {/if}
  </svg>
  <span class="cota num" style="left:{q.x + ((m.a[0] + m.b[0]) / 2) * esc}px; top:{q.y + ((m.a[1] + m.b[1]) / 2) * esc}px">{textoMedida(m)}</span>
{/snippet}

<div
  class="visor mesa"
  data-fondo={ajustes.fondo}
  data-lectura={ajustes.lectura}
  bind:this={caja}
  bind:clientWidth={ancho}
  bind:clientHeight={alto}
  onscroll={() => ((arriba = caja.scrollTop), (izq = caja.scrollLeft))}
  onwheel={rueda}
  tabindex="-1"
>
  <div
    class="lienzo"
    bind:this={lienzo}
    style="height:{geo.total}px; width:{anchoTotal}px; cursor:{cursor || 'default'}"
    onpointerdown={abajo}
    onpointermove={mover}
    onpointerup={arriba_}
    oncontextmenu={(e) => (e.preventDefault(), onmenu?.(e, !!p.seleccion && (p.seleccion.a.p !== p.seleccion.b.p || p.seleccion.a.i !== p.seleccion.b.i)))}
    role="presentation"
  >
    {#each visibles as i (p.id + ":" + i)}
      <Pagina
        {p}
        {i}
        w={g(i).w}
        h={g(i).h}
        x={g(i).x}
        y={g(i).y}
        {esc}
        escala={escalaImg || esc * dpr}
        visible={visibleEn(i)}
        resultados={resultados[i] ?? []}
        actual={p.busqueda.actual}
        sel={selRects[i] ?? []}
        enlaces={herr === "seleccionar" ? (enlaces[i]?.l ?? []) : []}
      />
    {/each}

    {#if trazo?.puntos?.length}
      {@const q = g(trazo.p)}
      <svg class="trazo" style="left:{q.x}px; top:{q.y}px; width:{q.w}px; height:{q.h}px" viewBox="0 0 {paginas[trazo.p].w} {paginas[trazo.p].h}">
        {#each Array.isArray(trazo.puntos[0][0]) ? trazo.puntos : [trazo.puntos] as l}
          <polyline points={l.map((pt) => pt.join(",")).join(" ")} fill="none" stroke={colorDe(doc.herramienta)} stroke-width={ajustes.grosor} stroke-linecap="round" stroke-linejoin="round" />
        {/each}
      </svg>
    {/if}

    {#each visibles as i (i)}
      {@const q = g(i)}
      {#if herr === "seleccionar" && campos[i]?.l.length}
        <Campos {p} pagina={i} campos={campos[i].l} {esc} x={q.x} y={q.y} />
      {/if}
      {#if herr === "seleccionar"}
        {#each anots[i]?.l ?? [] as a (a.i)}
          {@const mv = movido && movido.pg === i && movido.i === a.i ? movido : null}
          {@const caja = `width:${(a.r[2] - a.r[0]) * esc}px; height:${(a.r[3] - a.r[1]) * esc}px`}
          {#if mv}
            <!-- Hueco donde estaba y una copia «levantada» que sigue al ratón: la copia es
                 el trozo de la página donde está la anotación, recortado de su imagen. -->
            <span class="hueco-anot" style="left:{q.x + a.r[0] * esc}px; top:{q.y + a.r[1] * esc}px; {caja}"></span>
            <span
              class="fantasma"
              style="left:{q.x + (a.r[0] + mv.dx) * esc}px; top:{q.y + (a.r[1] + mv.dy) * esc}px; {caja};
                background-image:url({urlPagina(p, i, escalaImg || esc * dpr)}); background-size:{q.w}px {q.h}px;
                background-position:{-a.r[0] * esc}px {-a.r[1] * esc}px"
            ></span>
          {/if}
          <span
            class="anot"
            class:moviendo={mv}
            style="left:{q.x + (a.r[0] + (mv?.dx ?? 0)) * esc}px; top:{q.y + (a.r[1] + (mv?.dy ?? 0)) * esc}px; {caja}"
            onpointerdown={(e) => empezarMover(e, i, a)}
            role="presentation"
          >{#if !mv}<span class="pista-mover">{t("Arrastra para mover")}</span>{/if}</span>
        {/each}
      {/if}
      {#each p.tachones[i] ?? [] as r}
        <span class="tachon" style="left:{q.x + r[0] * esc}px; top:{q.y + r[1] * esc}px; width:{(r[2] - r[0]) * esc}px; height:{(r[3] - r[1]) * esc}px"></span>
      {/each}
      {#each p.medidas.filter((m) => m.p === i) as m}
        {@render medida(m, q, i)}
      {/each}
    {/each}

    {#if trazo?.desde && (doc.herramienta === "tachar_seguro" || doc.herramienta === "medir")}
      {@const q = g(trazo.p)}
      {@const m = { a: trazo.desde, b: trazo.hasta, caja: trazo.caja }}
      {#if doc.herramienta === "tachar_seguro"}
        <span class="tachon" style="left:{q.x + Math.min(m.a[0], m.b[0]) * esc}px; top:{q.y + Math.min(m.a[1], m.b[1]) * esc}px; width:{Math.abs(m.b[0] - m.a[0]) * esc}px; height:{Math.abs(m.b[1] - m.a[1]) * esc}px"></span>
      {:else}
        {@render medida(m, q, trazo.p)}
      {/if}
    {/if}

    {#if editor}
      {@const q = g(editor.p)}
      <div class="editor flotante" class:nota={editor.tipo === "nota"} style="left:{Math.min(q.x + editor.x * esc, anchoTotal - 272)}px; top:{q.y + editor.y * esc}px" onpointerdown={(e) => e.stopPropagation()} role="presentation">
        <!-- svelte-ignore a11y_autofocus -->
        <textarea
          bind:this={campoEditor}
          bind:value={editor.texto}
          autofocus
          rows={editor.tipo === "nota" ? 4 : 2}
          placeholder={editor.tipo === "nota" ? t("Escribe la nota…") : t("Escribe aquí…")}
          onkeydown={(e) => {
            if (e.key === "Escape") cerrarEditor(false);
            if (e.key === "Enter" && !e.shiftKey) (e.preventDefault(), cerrarEditor(true));
          }}
        ></textarea>
        <div class="pie">
          <button type="button" class="boton" onclick={() => cerrarEditor(false)}>{t("Cancelar")}</button>
          <button type="button" class="boton principal" onclick={() => cerrarEditor(true)}>{t("Guardar")}</button>
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  .visor { position: relative; flex: 1; min-width: 0; overflow: auto; outline: none; animation: tf-fade .25s ease-out; }
  /* Nada se sale por los lados (etiquetas, editor): así no aparece una barra horizontal. */
  .lienzo { position: relative; touch-action: none; overflow-x: clip; }
  .trazo { position: absolute; pointer-events: none; overflow: visible; }
  .editor { position: absolute; z-index: 4; padding: 8px; width: 260px; display: flex; flex-direction: column; gap: 8px; }
  .editor textarea { resize: vertical; border: 1px solid var(--line2); border-radius: 8px; background: var(--field); padding: 8px; font: 400 var(--fs-body)/1.4 var(--sans); outline: none; }
  .editor textarea:focus { border-color: var(--ink3); }
  .pie { display: flex; align-items: center; gap: 6px; justify-content: flex-end; }
  .pie { justify-content: flex-end; }
  /* Anotaciones que se pueden mover (firma, notas, dibujos, formas, textos). */
  .anot { position: absolute; z-index: 3; cursor: grab; border-radius: 4px; outline: 1.5px dashed transparent; outline-offset: 3px; transition: outline-color .15s; }
  .anot:hover { outline-color: rgba(27, 26, 25, 0.55); }
  .anot.moviendo { cursor: grabbing; outline-color: transparent; }
  .pista-mover {
    position: absolute; left: 50%; bottom: calc(100% + 8px); translate: -50% 4px; padding: 3px 9px; border-radius: 999px; white-space: nowrap;
    background: #1b1a19; color: #f7f6f3; font: 600 var(--fs-meta) var(--sans); box-shadow: var(--pastilla);
    opacity: 0; pointer-events: none; transition: opacity .15s, translate .15s;
  }
  .anot:hover .pista-mover { opacity: 1; translate: -50% 0; }
  .hueco-anot { position: absolute; z-index: 2; border-radius: 4px; outline: 1.5px dashed rgba(27, 26, 25, 0.45); outline-offset: 3px; background: rgba(27, 26, 25, 0.05); pointer-events: none; }
  .fantasma {
    position: absolute; z-index: 4; pointer-events: none; border-radius: 4px; background-repeat: no-repeat; background-color: #fff;
    outline: 2px solid #1b1a19; outline-offset: 3px; scale: 1.03; box-shadow: 0 14px 30px rgba(0, 0, 0, 0.28);
    animation: levantar .14s ease-out;
  }
  @keyframes levantar { from { scale: 1; box-shadow: 0 0 0 rgba(0, 0, 0, 0); } }
  .tachon { position: absolute; z-index: 2; background: #000; pointer-events: none; opacity: .85; }
  .medida { fill: rgba(27, 26, 25, 0.06); stroke: #1b1a19; stroke-width: 1.5; stroke-dasharray: 5 4; vector-effect: non-scaling-stroke; }
  .cota {
    position: absolute; z-index: 3; translate: -50% -50%; padding: 2px 8px; border-radius: 999px; pointer-events: none; white-space: nowrap;
    background: var(--ink); color: var(--win); font: 600 var(--fs-meta) var(--sans); box-shadow: var(--pastilla);
  }
</style>
