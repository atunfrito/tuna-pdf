// tuna-pdf · web. Sin dependencias. Los textos que cambian con el idioma vienen en window.TF.
(() => {
  const T = window.TF || {};
  const $ = (s, r = document) => r.querySelector(s);
  const $$ = (s, r = document) => [...r.querySelectorAll(s)];
  const quieto = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const REPO = "atunfrito/tuna-pdf";

  // ---- Tema (igual que en la app: sol y luna, con fundido) ----
  const raiz = document.documentElement;
  const temaActual = () => raiz.dataset.theme || (matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light");
  function pintarTema() {
    const t = temaActual();
    $$("[data-captura]").forEach((img) => { img.src = img.dataset[t === "dark" ? "oscura" : "clara"]; });
    $$(".seg-tema").forEach((s) => marcar(s, t));
  }
  function ponerTema(t) {
    const hacer = () => { raiz.dataset.theme = t; try { localStorage.setItem("tf-tema", t); } catch {} pintarTema(); };
    if (document.startViewTransition && !quieto) document.startViewTransition(hacer); else hacer();
  }

  // ---- Selectores segmentados con pastilla que se desliza ----
  function marcar(seg, valor) {
    const bs = $$("button", seg);
    bs.forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.v === valor)));
    const b = bs.find((x) => x.dataset.v === valor) || bs[0];
    const p = $(".pastilla", seg);
    if (p && b) { p.style.left = b.offsetLeft + "px"; p.style.width = b.offsetWidth + "px"; }
  }
  $$(".seg-tema").forEach((s) => s.addEventListener("click", (e) => { const b = e.target.closest("button"); if (b) ponerTema(b.dataset.v); }));
  pintarTema();
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => { if (!raiz.dataset.theme) pintarTema(); });

  // ---- El verbo de la portada va cambiando ----
  const mut = $(".mutante");
  if (mut && T.verbos && !quieto) {
    let i = 0;
    setInterval(() => {
      mut.classList.add("sale");
      setTimeout(() => { i = (i + 1) % T.verbos.length; mut.textContent = T.verbos[i]; mut.classList.remove("sale"); }, 230);
    }, 2200);
  }

  // ---- La ventana se endereza al bajar ----
  const ventana = $(".ventana");
  const nav = $(".nav");
  function alRodar() {
    nav.classList.toggle("flotando", scrollY > 8);
    if (!ventana || quieto) return;
    const r = ventana.getBoundingClientRect();
    const t = Math.min(1, Math.max(0, (r.top - innerHeight * 0.18) / (innerHeight * 0.6)));
    ventana.style.setProperty("--t", t.toFixed(3));
  }
  addEventListener("scroll", alRodar, { passive: true });
  addEventListener("resize", () => { alRodar(); $$(".seg").forEach((s) => { const b = $('button[aria-pressed="true"]', s); if (b) marcar(s, b.dataset.v); }); });
  alRodar();

  // ---- Aparecer al bajar ----
  const io = new IntersectionObserver((es) => es.forEach((e) => { if (e.isIntersecting) { e.target.classList.add("vista"); io.unobserve(e.target); } }), { rootMargin: "0px 0px -8% 0px" });
  $$(".sube").forEach((el) => io.observe(el));

  // ---- Pruébala: resaltar, subrayar, tachar y firmar una hoja ----
  const papel = $(".papel");
  if (papel) {
    const CLASE = { resaltar: "res", subrayar: "raya", tachar: "tac" };
    const PASTILLA = "\u2588";
    let herr = "tachar";
    $$(".papel [data-t]").forEach((p) => {
      const trozos = p.innerHTML.split(/(\[[^\]]+\]|\s+)/).filter(Boolean);
      p.innerHTML = trozos.map((x) => {
        if (/^\s+$/.test(x)) return " ";
        const dato = x[0] === "[";
        return dato ? `<span class="p" role="button" tabindex="0" data-dato>${x.slice(1, -1)}</span>` : `<span class="p">${x}</span>`;
      }).join("");
    });
    const ps = $$(".papel .p");
    // Lo que queda dentro del archivo con cada forma de tapar.
    const pintar = () => {
      const limpio = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;");
      const parrafos = $$(".papel [data-t]");
      const texto = (fn) => parrafos.map((p) => $$(".p", p).map((e) => (e.classList.contains("tac") ? fn(e.textContent) : limpio(e.textContent))).join(" ")).join("<br>");
      $("#capa").innerHTML = texto((s) => `<mark>${limpio(s)}</mark>`);
      $("#seguro").innerHTML = texto((s) => `<i>${PASTILLA.repeat(Math.max(3, Math.min(10, s.length)))}</i>`);
    };
    const usar = (e, poner) => { e.classList.toggle(CLASE[herr], poner); pintar(); };
    let pintando = null;
    papel.addEventListener("pointerdown", (ev) => {
      const e = ev.target.closest(".p"); if (!e) return;
      pintando = !e.classList.contains(CLASE[herr]); usar(e, pintando);
      if (ev.pointerType !== "touch") ev.preventDefault();
    });
    papel.addEventListener("pointerover", (ev) => { const e = ev.target.closest(".p"); if (e && pintando !== null && ev.pointerType !== "touch") usar(e, pintando); });
    addEventListener("pointerup", () => (pintando = null));
    addEventListener("pointercancel", () => (pintando = null));
    papel.addEventListener("keydown", (ev) => {
      if ((ev.key === "Enter" || ev.key === " ") && ev.target.matches(".p")) { ev.preventDefault(); usar(ev.target, !ev.target.classList.contains(CLASE[herr])); }
    });
    const botones = $$(".herr button");
    const elegir = (h) => { herr = h; botones.forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.h === h))); };
    botones.forEach((b) => b.addEventListener("click", () => elegir(b.dataset.h)));
    elegir("tachar");

    // La firma: un lienzo donde se dibuja con el ratón o el dedo.
    const caja = $(".rubrica"), lienzo = $("canvas", caja), c = lienzo.getContext("2d");
    let ultimo = null;
    const medir = () => {
      const k = devicePixelRatio || 1;
      if (lienzo.width === Math.round(lienzo.clientWidth * k)) return;
      lienzo.width = Math.round(lienzo.clientWidth * k); lienzo.height = Math.round(lienzo.clientHeight * k);
      c.scale(k, k); c.lineWidth = 2.4; c.lineCap = c.lineJoin = "round"; c.strokeStyle = "#1b2a6b";
    };
    lienzo.addEventListener("pointerdown", (e) => { medir(); lienzo.setPointerCapture(e.pointerId); ultimo = [e.offsetX, e.offsetY]; caja.classList.add("firmada"); });
    lienzo.addEventListener("pointermove", (e) => { if (!ultimo) return; c.beginPath(); c.moveTo(...ultimo); ultimo = [e.offsetX, e.offsetY]; c.lineTo(...ultimo); c.stroke(); });
    ["pointerup", "pointercancel"].forEach((n) => lienzo.addEventListener(n, () => (ultimo = null)));

    const empezar = () => {
      ps.forEach((e) => (e.className = "p"));
      $$(".papel [data-dato]").slice(0, 2).forEach((e) => e.classList.add("tac"));
      c.clearRect(0, 0, lienzo.width, lienzo.height); caja.classList.remove("firmada"); elegir("tachar"); pintar();
    };
    $(".limpiar").addEventListener("click", empezar);
    empezar();
  }

  // ---- Privacidad: la luz sigue al ratón ----
  const priv = $(".privada");
  if (priv && !quieto && matchMedia("(hover: hover)").matches) {
    priv.addEventListener("pointermove", (e) => {
      const r = priv.getBoundingClientRect();
      priv.style.setProperty("--mx", ((e.clientX - r.left) / r.width) * 100 + "%");
      priv.style.setProperty("--my", ((e.clientY - r.top) / r.height) * 100 + "%");
    });
  }

  // ---- Datos de GitHub: versión, descargas y estrellas ----
  // La primera frase de las notas de la versión (.github/notas/vX.md): en inglés,
  // el primer párrafo; en español, el que empieza por «**En español:**».
  function novedad(md) {
    const ps = md.split(/\r?\n\s*\r?\n/).map((p) => p.trim()).filter((p) => p && !p.startsWith(">"));
    let p = raiz.lang === "es" ? ps.find((x) => /^\*\*En español:?\*\*/i.test(x)) : ps[0];
    if (!p) return "";
    p = p.replace(/^\*\*[^*]+\*\*:?\s*/, "").replace(/[*_`]/g, "").replace(/\[([^\]]+)\]\([^)]*\)/g, "$1");
    p = p.split(/(?<=[.!?])\s/)[0].replace(/[.:]\s*$/, "");
    if (p.length > 72) p = p.slice(0, 72).replace(/\s+\S*$/, "") + "…";
    return p.startsWith("tuna-") ? p : p.charAt(0).toUpperCase() + p.slice(1);
  }
  const fmt = (n) => new Intl.NumberFormat(raiz.lang).format(n);
  function contarHasta(el, n) {
    if (quieto) { el.textContent = fmt(n); return; }
    const t0 = performance.now(), d = 1400;
    const paso = (t) => { const k = Math.min(1, (t - t0) / d); el.textContent = fmt(Math.round(n * (1 - Math.pow(1 - k, 3)))); if (k < 1) requestAnimationFrame(paso); };
    requestAnimationFrame(paso);
  }
  const alVer = (el, fn) => { const o = new IntersectionObserver(([e]) => { if (e.isIntersecting) { o.disconnect(); fn(); } }); o.observe(el); };
  fetch(`https://api.github.com/repos/${REPO}`).then((r) => r.ok && r.json()).then((d) => {
    if (!d) return;
    $$("[data-estrellas]").forEach((el) => (el.textContent = fmt(d.stargazers_count)));
    const c = $("#c-estrellas"); if (c) alVer(c, () => contarHasta(c, d.stargazers_count));
  }).catch(() => {});
  fetch(`https://api.github.com/repos/${REPO}/releases?per_page=100`).then((r) => r.ok && r.json()).then((rs) => {
    if (!Array.isArray(rs)) return;
    const pub = rs.filter((r) => !r.draft && !r.prerelease);
    const total = pub.reduce((s, r) => s + r.assets.filter((a) => /\.(exe|zip)$/.test(a.name)).reduce((x, a) => x + a.download_count, 0), 0);
    const c = $("#c-descargas"); if (c && total) alVer(c, () => contarHasta(c, total));
    const ult = pub[0]; if (!ult) return;
    const v = ult.tag_name.replace(/^v/, "");
    const exe = ult.assets.find((a) => /setup\.exe$/.test(a.name));
    const zip = ult.assets.find((a) => /portable\.zip$/.test(a.name));
    $$("[data-version]").forEach((el) => (el.textContent = v));
    const nov = novedad(ult.body || "");
    if (nov) $$("[data-novedad]").forEach((el) => (el.textContent = nov));
    if (exe) {
      $$("[data-descarga]").forEach((a) => (a.href = exe.browser_download_url));
      $$("[data-peso]").forEach((el) => (el.textContent = (exe.size / 1048576).toFixed(1).replace(".", T.coma || ".") + " MB"));
    }
    if (zip) $$("[data-portable]").forEach((a) => (a.href = zip.browser_download_url));
    try {
      localStorage.setItem("tp-ult-" + raiz.lang, JSON.stringify({ v, n: nov, e: exe && exe.browser_download_url, z: zip && zip.browser_download_url, p: exe && (exe.size / 1048576).toFixed(1).replace(".", T.coma || ".") + " MB" }));
    } catch {}
  }).catch(() => {});
})();

// ---- Preguntas: la respuesta se abre y se cierra con suavidad ----
(() => {
  const suave = !matchMedia("(prefers-reduced-motion: reduce)").matches;
  document.querySelectorAll(".preguntas details").forEach((d) => {
    const s = d.querySelector("summary"), p = d.querySelector("p");
    const cuerpo = document.createElement("div");
    cuerpo.className = "cuerpo"; d.insertBefore(cuerpo, p); cuerpo.append(p);
    let anim = null;
    s.addEventListener("click", (e) => {
      if (!suave) return;
      e.preventDefault();
      anim?.cancel();
      const abrir = !d.open || d.classList.contains("cerrando");
      const desde = cuerpo.offsetHeight;
      if (abrir) {
        // se abre con el texto aún escondido y, al siguiente fotograma, se deja aparecer
        d.classList.add("cerrando"); d.open = true;
        requestAnimationFrame(() => requestAnimationFrame(() => d.classList.remove("cerrando")));
      }
      else d.classList.add("cerrando");
      const hasta = abrir ? cuerpo.scrollHeight : 0;
      anim = cuerpo.animate([{ height: desde + "px" }, { height: hasta + "px" }], { duration: abrir ? 420 : 320, easing: "cubic-bezier(0.2, 0.8, 0.2, 1)" });
      anim.onfinish = () => { anim = null; if (!abrir) { d.open = false; d.classList.remove("cerrando"); } };
    });
  });
})();
