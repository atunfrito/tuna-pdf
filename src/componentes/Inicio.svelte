<script>
  // Pantalla de inicio (como la de PdfCraft): bienvenida, herramientas
  // recomendadas, abrir archivo y los recientes.
  import { FolderOpen, FileText, X, LoaderCircle, LayoutGrid, MessageSquarePlus, PenLine, ShieldCheck, Combine, ScanText } from "@lucide/svelte";
  import { doc, abrir, pedirArchivo, quitarReciente, unirPdfs } from "../lib/pdf.svelte.js";
  import { ajustes } from "../lib/ajustes.svelte.js";
  import { t } from "../lib/i18n.svelte.js";
  import logo from "../assets/logo.svg";

  // Las recomendadas piden un PDF y luego abren su herramienta.
  let { onherramienta } = $props();
  const RECOMENDADAS = $derived([
    { id: "organizar", icono: LayoutGrid, nombre: t("Organizar páginas"), pista: t("Ordenar · Girar · Borrar") },
    { id: "comentar", icono: MessageSquarePlus, nombre: t("Añadir comentarios"), pista: t("Notas · Resaltar · Subrayar") },
    { id: "firmar", icono: PenLine, nombre: t("Rellenar y firmar"), pista: t("Formularios · Tu firma") },
    { id: "proteger", icono: ShieldCheck, nombre: t("Proteger un PDF"), pista: t("Contraseña · Tachado seguro") },
    { id: "ocr", icono: ScanText, nombre: t("Escanear y OCR"), pista: t("Texto que se puede buscar") },
  ]);

  async function usar(h) {
    const antes = doc.pestanas.length;
    await pedirArchivo();
    if (doc.pestanas.length > antes) onherramienta?.(h.id);
  }
</script>

<div class="inicio mesa" data-fondo={ajustes.fondo}>
  <div class="columna">
    <div class="hola">
      <img src={logo} alt="" width="56" height="56" draggable="false" />
      <span>
        <h1>{t("Te damos la bienvenida a")} <span class="marca">tuna-read<i>.</i></span></h1>
        <p>{t("Tu mesa de trabajo de PDF: en tu equipo, privada y rápida.")}</p>
      </span>
    </div>

    <section class="tarjeta">
      <h2>{t("Herramientas recomendadas")}</h2>
      <div class="rejilla">
        {#each RECOMENDADAS as h (h.id)}
          <button type="button" class="herr" onclick={() => usar(h)}>
            <span class="cab"><h.icono size={17} strokeWidth={1.75} /><b>{h.nombre}</b></span>
            <span class="pista">{h.pista}</span>
            <span class="usar">{t("Usar")}</span>
          </button>
        {/each}
        <button type="button" class="herr" onclick={unirPdfs}>
          <span class="cab"><Combine size={17} strokeWidth={1.75} /><b>{t("Combinar archivos")}</b></span>
          <span class="pista">{t("Varios PDF en uno")}</span>
          <span class="usar">{t("Usar")}</span>
        </button>
        <button type="button" class="abrir" onclick={pedirArchivo} disabled={doc.cargando}>
          {#if doc.cargando}<LoaderCircle size={22} strokeWidth={1.75} class="gira" />{:else}<FolderOpen size={22} strokeWidth={1.75} />{/if}
          <b>{t("Abrir archivo")}</b>
          <kbd>Ctrl O</kbd>
        </button>
      </div>
      {#if doc.error}<p class="error">{doc.error}</p>{/if}
    </section>

    {#if ajustes.recientes.length}
      <section class="recientes">
        <h2>{t("Recientes")}</h2>
        {#each ajustes.recientes as r (r.ruta)}
          <div class="reciente">
            <button type="button" class="fila-r" onclick={() => abrir(r.ruta)} title={r.ruta}>
              <FileText size={20} strokeWidth={1.6} />
              <span class="txt"><b>{r.nombre}</b><span class="ruta">{r.ruta}</span></span>
              <span class="pag num">{t("Página")} {r.pagina + 1}</span>
            </button>
            <button type="button" class="ico quitar" title={t("Quitar de recientes")} onclick={() => quitarReciente(r.ruta)}><X size={13} strokeWidth={2} /></button>
          </div>
        {/each}
      </section>
    {/if}

    <section class="privacidad">
      <span class="etiqueta">{t("Privacidad")}</span>
      <p>{t("tuna-read funciona sin conexión: sin cuentas, sin telemetría y sin subir nada a ninguna nube.")}</p>
    </section>
  </div>
</div>

<style>
  .inicio { flex: 1; min-width: 0; overflow-y: auto; }
  .columna { max-width: 1040px; margin: 0 auto; padding: 36px 40px 48px; display: flex; flex-direction: column; gap: 22px; animation: tf-up .3s ease-out; }
  .hola { display: flex; align-items: center; gap: 16px; }
  .hola img { display: block; filter: drop-shadow(0 6px 14px rgba(155, 11, 34, 0.22)); }
  h1 { margin: 0; font-size: 24px; font-weight: 700; letter-spacing: -0.02em; display: flex; align-items: baseline; gap: 8px; }
  h1 .marca { font-size: 30px; font-weight: 400; letter-spacing: 0; }
  .hola p { margin: 4px 0 0; color: var(--ink2); }
  h2 { margin: 0 0 14px; font-size: var(--fs-lead); font-weight: 700; letter-spacing: -0.01em; }
  .tarjeta { padding: 20px; border-radius: 14px; background: var(--win); box-shadow: 0 0 0 1px var(--line2); }
  .rejilla { display: grid; grid-template-columns: repeat(auto-fill, minmax(190px, 1fr)); gap: 12px; }
  .herr {
    display: flex; flex-direction: column; align-items: flex-start; gap: 6px; padding: 14px 16px; min-height: 108px; text-align: left;
    border: 0; border-radius: 12px; background: var(--field); color: var(--ink); box-shadow: 0 0 0 1px var(--line); transition: box-shadow .15s, transform .15s;
  }
  .herr:hover { box-shadow: 0 0 0 1px var(--ink3), var(--pastilla); transform: translateY(-1px); }
  .herr .cab { display: flex; align-items: center; gap: 9px; color: var(--ink); }
  .herr b { font-weight: 600; font-size: var(--fs-body); }
  .herr .pista { font-size: var(--fs-small); color: var(--ink2); }
  .usar { margin-top: auto; font: 600 var(--fs-small) var(--sans); color: var(--ink); text-decoration: underline; text-decoration-color: var(--line2); text-underline-offset: 3px; }
  .herr:hover .usar { text-decoration-color: var(--ink); }
  .abrir {
    min-height: 108px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 8px; border: 0; border-radius: 12px;
    background: var(--ink); color: var(--win); transition: opacity .15s;
  }
  .abrir:hover { opacity: .88; }
  .abrir b { font-weight: 600; }
  .abrir kbd { font: 500 var(--fs-meta) var(--mono); opacity: .6; }
  .error { color: var(--red); margin: 12px 0 0; }
  .recientes h2 { margin-bottom: 8px; }
  .reciente { display: flex; align-items: center; border-radius: 10px; transition: background-color .15s; }
  .reciente:hover { background: var(--hov); }
  .fila-r { flex: 1; min-width: 0; display: flex; align-items: center; gap: 12px; padding: 9px 12px; border: 0; background: none; color: var(--ink2); text-align: left; }
  .fila-r .txt { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
  .fila-r b { color: var(--ink); font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .ruta { font: 400 var(--fs-meta) var(--mono); color: var(--ink3); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .pag { font-size: var(--fs-small); color: var(--ink3); white-space: nowrap; }
  .quitar { height: 26px; min-width: 26px; padding: 0; margin-right: 8px; opacity: 0; }
  .reciente:hover .quitar { opacity: 1; }
  .privacidad p { margin: 6px 0 0; color: var(--ink2); font-size: var(--fs-small); }
</style>
