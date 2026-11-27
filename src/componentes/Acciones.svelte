<script>
  // Diálogos de las acciones del documento: propiedades (editables), contraseña,
  // firma con certificado, comprimir, exportar, dividir y reconocer texto (OCR).
  import { X, FolderOpen, Lock, LockOpen, BadgeCheck, LoaderCircle } from "@lucide/svelte";
  import Segmentado from "./Segmentado.svelte";
  import { activa, invocar, cambiar, avisar, abrir, propiedades, pedirCarpeta, pedirGuardar, tamTexto } from "../lib/pdf.svelte.js";
  import { ajustes } from "../lib/ajustes.svelte.js";
  import { t } from "../lib/i18n.svelte.js";

  let { tipo, oncerrar } = $props();
  const p = activa();
  const base = p.nombre.replace(/\.pdf$/i, "");
  let ocupado = $state(false);

  async function trabajar(f) {
    ocupado = true;
    try {
      await f();
    } catch (e) {
      avisar(String(e), "err");
    } finally {
      ocupado = false;
    }
  }

  // ---- Propiedades --------------------------------------------------------------
  let props = $state(null);
  let meta = $state({ titulo: "", autor: "", asunto: "", claves: "" });
  let firmas = $state([]);
  let protegido = $state(false);
  if (tipo === "propiedades") {
    propiedades(p).then((r) => {
      props = r;
      for (const k in meta) meta[k] = r.props[k] ?? "";
    });
    invocar("firmas", { id: p.id }).then((f) => (firmas = f));
  }
  if (tipo === "proteger") invocar("protegido", { id: p.id }).then((v) => (protegido = v));
  const fecha = (d) => {
    const m = /D:(\d{4})(\d{2})(\d{2})(\d{2})?(\d{2})?/.exec(d ?? "");
    return m ? new Date(+m[1], m[2] - 1, +m[3], +(m[4] ?? 0), +(m[5] ?? 0)).toLocaleString(ajustes.idioma) : d;
  };
  const guardarMeta = () => trabajar(async () => (await cambiar(p, "poner_metadatos", { campos: $state.snapshot(meta) })) && oncerrar());

  // ---- Contraseña -------------------------------------------------------------------
  let pr = $state({ abrir: "", permisos: "", imprimir: true, copiar: true, editar: true });
  const proteger = (quitar) =>
    trabajar(async () => {
      if (await cambiar(p, "proteger", { p: quitar ? null : $state.snapshot(pr) })) {
        avisar(quitar ? t("Se guardará sin contraseña") : t("Se guardará con contraseña"), "ok", t("Pulsa Guardar para aplicarlo."));
        oncerrar();
      }
    });

  // ---- Firma con certificado -----------------------------------------------------
  let motivo = $state("");
  const firmar = () =>
    trabajar(async () => {
      const ruta = await pedirGuardar(`${base} (firmado).pdf`);
      if (!ruta) return;
      const quien = await invocar("firmar_digital", { id: p.id, ruta, motivo });
      if (!quien) return;
      avisar(t("Firmado"), "ok", quien);
      oncerrar();
      abrir(ruta);
    });

  // ---- Comprimir ---------------------------------------------------------------------
  let calidad = $state("media");
  const NIVELES = { alta: [85, 2400], media: [70, 1600], baja: [50, 1100] };
  const comprimir = () =>
    trabajar(async () => {
      const [c, l] = NIVELES[calidad];
      const r = await cambiar(p, "comprimir", { calidad: c, lado: l });
      if (r) {
        avisar(`${tamTexto(r.antes)} → ${tamTexto(r.despues)}`, "ok", t("Pulsa Guardar para aplicarlo."));
        oncerrar();
      }
    });

  // ---- Exportar ----------------------------------------------------------------------
  let formato = $state("png");
  let ppp = $state(150);
  let cuales = $state("todas");
  const exportar = () =>
    trabajar(async () => {
      if (formato === "txt") {
        const ruta = await pedirGuardar(`${base}.txt`, "txt", "Texto");
        if (!ruta) return;
        await invocar("exportar_texto", { id: p.id, ruta });
        avisar(t("Guardado"), "ok", ruta.split(/[\\/]/).pop());
      } else {
        const carpeta = await pedirCarpeta();
        if (!carpeta) return;
        const paginas = cuales === "todas" ? p.paginas.map((_, i) => i) : [p.vista.pagina];
        const n = await invocar("exportar_imagenes", { id: p.id, paginas, ppp, carpeta, base, jpg: formato === "jpg" });
        avisar(t("{n} imágenes guardadas", { n }), "ok", carpeta);
        invocar("mostrar_en_carpeta", { ruta: carpeta });
      }
      oncerrar();
    });

  // ---- Dividir -----------------------------------------------------------------------
  let cada = $state(Math.max(1, Math.min(10, Math.ceil(p.paginas.length / 2))));
  const dividir = () =>
    trabajar(async () => {
      const carpeta = await pedirCarpeta();
      if (!carpeta) return;
      const r = await invocar("dividir", { id: p.id, cada: Number(cada), cortes: [], carpeta, base });
      avisar(t("{n} archivos creados", { n: r.length }), "ok", carpeta);
      invocar("mostrar_en_carpeta", { ruta: r[0] });
      oncerrar();
    });

  // ---- OCR ---------------------------------------------------------------------------
  let ocrCuales = $state("sin-texto");
  const ocr = () =>
    trabajar(async () => {
      const paginas = ocrCuales === "actual" ? [p.vista.pagina] : p.paginas.map((_, i) => i);
      const r = await cambiar(p, "ocr", { paginas, todas: ocrCuales !== "sin-texto" }, { todas: true });
      if (r) {
        avisar(t("Texto reconocido en {n} páginas", { n: r.hechas }), "ok", r.hechas ? t("Ya se puede buscar y copiar.") : t("Todas tenían texto."));
        oncerrar();
      }
    });

  const TITULOS = {
    propiedades: "Propiedades",
    proteger: "Contraseña",
    firmar: "Firmar con certificado",
    comprimir: "Comprimir",
    exportar: "Exportar",
    dividir: "Dividir",
    ocr: "Reconocer texto (OCR)",
  };
</script>

<div class="velo" onclick={(e) => e.target === e.currentTarget && !ocupado && oncerrar()} onkeydown={(e) => e.key === "Escape" && !ocupado && oncerrar()} role="presentation">
  <div class="modal caja">
    <div class="cab">
      <h2>{t(TITULOS[tipo])}</h2>
      <button type="button" class="ico" aria-label={t("Cerrar")} onclick={oncerrar} disabled={ocupado}><X size={16} strokeWidth={1.75} /></button>
    </div>

    {#if tipo === "propiedades"}
      <p class="nombre">{p.nombre}</p>
      <div class="form">
        <label><span>{t("Título")}</span><input class="campo" bind:value={meta.titulo} /></label>
        <label><span>{t("Autor")}</span><input class="campo" bind:value={meta.autor} /></label>
        <label><span>{t("Asunto")}</span><input class="campo" bind:value={meta.asunto} /></label>
        <label><span>{t("Palabras clave")}</span><input class="campo" bind:value={meta.claves} /></label>
      </div>
      {#if props}
        <dl>
          {#each [["creador", "Creador"], ["productor", "Productor"], ["creado", "Creado"], ["modificado", "Modificado"], ["version", "Versión"], ["paginas", "Páginas"]] as [k, n]}
            {#if props.props[k]}<dt>{t(n)}</dt><dd>{k === "creado" || k === "modificado" ? fecha(props.props[k]) : props.props[k]}</dd>{/if}
          {/each}
          {#if props.archivo}<dt>{t("Tamaño")}</dt><dd class="mono">{tamTexto(props.archivo[0])}</dd><dt>{t("Carpeta")}</dt><dd class="mono ruta">{props.archivo[1]}</dd>{/if}
          <dt>{t("Firmas")}</dt>
          <dd>
            {#if firmas.length}
              {#each firmas as [mot, f]}<span class="firma"><BadgeCheck size={13} strokeWidth={2} />{fecha(f)}{mot ? ` · ${mot}` : ""}</span>{/each}
              <span class="pista">{t("tuna-read no comprueba si la firma es válida.")}</span>
            {:else}{t("No")}{/if}
          </dd>
        </dl>
      {/if}
      <div class="pie">
        <button type="button" class="boton" onclick={() => invocar("mostrar_en_carpeta", { ruta: p.ruta })}><FolderOpen size={14} strokeWidth={2} />{t("Mostrar en la carpeta")}</button>
        <span class="hueco"></span>
        <button type="button" class="boton principal" onclick={guardarMeta} disabled={ocupado}>{t("Aplicar")}</button>
      </div>
    {:else if tipo === "proteger"}
      <p class="pista">{t("Se usa cifrado AES de 256 bits. Sin la contraseña no se puede abrir.")}</p>
      <div class="form">
        <label><span>{t("Contraseña para abrir")}</span><input class="campo" type="password" bind:value={pr.abrir} autocomplete="new-password" /></label>
        <label><span>{t("Contraseña de permisos (opcional)")}</span><input class="campo" type="password" bind:value={pr.permisos} autocomplete="new-password" /></label>
      </div>
      <div class="ajuste"><span>{t("Permitir imprimir")}</span><Segmentado opciones={[{ valor: true, etiqueta: t("Sí") }, { valor: false, etiqueta: t("No") }]} valor={pr.imprimir} onelegir={(v) => (pr.imprimir = v)} ancho={44} /></div>
      <div class="ajuste"><span>{t("Permitir copiar texto")}</span><Segmentado opciones={[{ valor: true, etiqueta: t("Sí") }, { valor: false, etiqueta: t("No") }]} valor={pr.copiar} onelegir={(v) => (pr.copiar = v)} ancho={44} /></div>
      <div class="ajuste"><span>{t("Permitir cambiar páginas")}</span><Segmentado opciones={[{ valor: true, etiqueta: t("Sí") }, { valor: false, etiqueta: t("No") }]} valor={pr.editar} onelegir={(v) => (pr.editar = v)} ancho={44} /></div>
      <div class="pie">
        {#if protegido}<button type="button" class="boton" onclick={() => proteger(true)}><LockOpen size={14} strokeWidth={2} />{t("Quitar contraseña")}</button>{/if}
        <span class="hueco"></span>
        <button type="button" class="boton principal" onclick={() => proteger(false)} disabled={!pr.abrir && !pr.permisos}><Lock size={14} strokeWidth={2} />{t("Poner contraseña")}</button>
      </div>
    {:else if tipo === "firmar"}
      <p class="pista">{t("Firma digital con un certificado instalado en Windows (FNMT, DNIe…). Se guarda una copia firmada; si la cambias después, la firma deja de valer.")}</p>
      <div class="form"><label><span>{t("Motivo (opcional)")}</span><input class="campo" bind:value={motivo} placeholder={t("Conforme")} /></label></div>
      <div class="pie">
        <span class="hueco"></span>
        <button type="button" class="boton principal" onclick={firmar} disabled={ocupado}><BadgeCheck size={14} strokeWidth={2} />{t("Elegir certificado y firmar")}</button>
      </div>
    {:else if tipo === "comprimir"}
      <p class="pista">{t("Vuelve a guardar las fotos más ligeras y quita lo que no se usa. El texto no pierde calidad.")}</p>
      <div class="ajuste">
        <span>{t("Calidad de las imágenes")}</span>
        <Segmentado opciones={[{ valor: "alta", etiqueta: t("Alta") }, { valor: "media", etiqueta: t("Media") }, { valor: "baja", etiqueta: t("Baja") }]} valor={calidad} onelegir={(v) => (calidad = v)} />
      </div>
      <div class="pie"><span class="hueco"></span><button type="button" class="boton principal" onclick={comprimir} disabled={ocupado}>{#if ocupado}<LoaderCircle size={14} class="gira" />{/if}{t("Comprimir")}</button></div>
    {:else if tipo === "exportar"}
      <div class="ajuste">
        <span>{t("Formato")}</span>
        <Segmentado opciones={[{ valor: "png", etiqueta: "PNG" }, { valor: "jpg", etiqueta: "JPG" }, { valor: "txt", etiqueta: t("Texto") }]} valor={formato} onelegir={(v) => (formato = v)} />
      </div>
      {#if formato !== "txt"}
        <div class="ajuste">
          <span>{t("Resolución")}</span>
          <Segmentado opciones={[96, 150, 300].map((v) => ({ valor: v, etiqueta: `${v} ppp` }))} valor={ppp} onelegir={(v) => (ppp = v)} />
        </div>
        <div class="ajuste">
          <span>{t("Páginas")}</span>
          <Segmentado opciones={[{ valor: "todas", etiqueta: t("Todas") }, { valor: "actual", etiqueta: t("Esta") }]} valor={cuales} onelegir={(v) => (cuales = v)} />
        </div>
      {/if}
      <div class="pie"><span class="hueco"></span><button type="button" class="boton principal" onclick={exportar} disabled={ocupado}>{#if ocupado}<LoaderCircle size={14} class="gira" />{/if}{t("Exportar")}</button></div>
    {:else if tipo === "dividir"}
      <div class="ajuste">
        <span>{t("Un archivo cada")}</span>
        <span class="cada"><input class="campo num" type="number" min="1" max={p.paginas.length} bind:value={cada} /> {t("páginas")}</span>
      </div>
      <p class="pista">{t("Saldrán {n} archivos.", { n: Math.ceil(p.paginas.length / Math.max(1, Number(cada) || 1)) })} {t("Para sacar páginas sueltas, usa Organizar › Extraer.")}</p>
      <div class="pie"><span class="hueco"></span><button type="button" class="boton principal" onclick={dividir} disabled={ocupado}>{t("Elegir carpeta y dividir")}</button></div>
    {:else if tipo === "ocr"}
      <p class="pista">{t("Usa el reconocimiento de texto de Windows: las páginas escaneadas se podrán buscar y copiar. Lo que se ve no cambia.")}</p>
      <div class="ajuste">
        <span>{t("Páginas")}</span>
        <Segmentado opciones={[{ valor: "sin-texto", etiqueta: t("Sin texto") }, { valor: "actual", etiqueta: t("Esta") }, { valor: "todas", etiqueta: t("Todas") }]} valor={ocrCuales} onelegir={(v) => (ocrCuales = v)} />
      </div>
      <div class="pie"><span class="hueco"></span><button type="button" class="boton principal" onclick={ocr} disabled={ocupado}>{#if ocupado}<LoaderCircle size={14} class="gira" />{t("Reconociendo…")}{:else}{t("Reconocer texto")}{/if}</button></div>
    {/if}
  </div>
</div>

<style>
  .caja { width: 460px; max-height: calc(100vh - 60px); overflow-y: auto; padding: 20px 22px 18px; display: flex; flex-direction: column; gap: 10px; }
  .cab { display: flex; align-items: center; justify-content: space-between; }
  h2 { margin: 0; font-size: var(--fs-title); font-weight: 700; }
  .pista { margin: 0; color: var(--ink2); font-size: var(--fs-small); line-height: 1.45; }
  .nombre { margin: 0; font-weight: 600; word-break: break-all; }
  .form { display: flex; flex-direction: column; gap: 8px; }
  .form label { display: flex; flex-direction: column; gap: 4px; }
  .form label span { font-size: var(--fs-meta); color: var(--ink3); font-weight: 600; }
  .ajuste { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 40px; border-bottom: 1px solid var(--line); font-size: var(--fs-body); }
  .cada { display: flex; align-items: center; gap: 8px; color: var(--ink2); }
  .cada input { width: 70px; }
  dl { display: grid; grid-template-columns: max-content 1fr; gap: 7px 16px; margin: 4px 0 0; font-size: var(--fs-small); }
  dt { color: var(--ink3); }
  dd { margin: 0; word-break: break-word; display: flex; flex-direction: column; gap: 3px; }
  .mono { font-family: var(--mono); }
  .ruta { color: var(--ink2); }
  .firma { display: inline-flex; align-items: center; gap: 5px; }
  .pie { display: flex; gap: 8px; margin-top: 6px; }
  .hueco { flex: 1; }
</style>
