<script>
  // Diálogos pequeños: contraseña, propiedades y ajustes (con «acerca de»).
  import { Sun, Moon, FolderOpen, X } from "@lucide/svelte";
  import Segmentado from "./Segmentado.svelte";
  import { doc, abrir, activa, propiedades, invocar } from "../lib/pdf.svelte.js";
  import { ajustes, guardar, ponerTema, ponerIdioma } from "../lib/ajustes.svelte.js";
  import { t } from "../lib/i18n.svelte.js";
  import logo from "../assets/logo.svg";

  let { tipo, oncerrar } = $props();

  let clave = $state("");
  let props = $state(null);
  $effect(() => {
    if (tipo === "propiedades" && activa()) propiedades(activa()).then((r) => (props = r));
  });

  const tam = (b) => (b > 1 << 20 ? `${(b / (1 << 20)).toFixed(1)} MB` : `${Math.max(1, Math.round(b / 1024))} KB`);
  const fecha = (d) => {
    const m = /D:(\d{4})(\d{2})(\d{2})(\d{2})?(\d{2})?/.exec(d ?? "");
    return m ? new Date(+m[1], m[2] - 1, +m[3], +(m[4] ?? 0), +(m[5] ?? 0)).toLocaleString(ajustes.idioma) : d;
  };
  const FILAS = [["titulo", "Título"], ["autor", "Autor"], ["asunto", "Asunto"], ["claves", "Palabras clave"], ["creador", "Creador"], ["productor", "Productor"], ["creado", "Creado"], ["modificado", "Modificado"], ["version", "Versión"], ["paginas", "Páginas"]];
</script>

<div class="velo" onclick={(e) => e.target === e.currentTarget && oncerrar()} onkeydown={(e) => e.key === "Escape" && oncerrar()} role="presentation">
  {#if tipo === "clave"}
    <form class="modal caja" onsubmit={(e) => (e.preventDefault(), abrir(doc.pideClave.ruta, clave))}>
      <h2>{t("Este PDF tiene contraseña")}</h2>
      <p class="pista mono">{doc.pideClave.ruta.split(/[\\/]/).pop()}</p>
      <!-- svelte-ignore a11y_autofocus -->
      <input class="campo" type="password" bind:value={clave} placeholder={t("Contraseña")} autofocus />
      {#if doc.pideClave.mal}<p class="error">{t("Contraseña incorrecta")}</p>{/if}
      <div class="pie">
        <button type="button" class="boton" onclick={() => ((doc.pideClave = null), oncerrar())}>{t("Cancelar")}</button>
        <button type="submit" class="boton principal" disabled={!clave}>{t("Abrir")}</button>
      </div>
    </form>
  {:else if tipo === "propiedades"}
    {@const p = activa()}
    <div class="modal caja ancha">
      <div class="cab">
        <h2>{t("Propiedades")}</h2>
        <button type="button" class="ico" aria-label={t("Cerrar")} onclick={oncerrar}><X size={16} strokeWidth={1.75} /></button>
      </div>
      <p class="nombre">{p.nombre}</p>
      {#if props}
        <dl>
          {#each FILAS as [k, n]}
            {#if props.props[k]}
              <dt>{t(n)}</dt>
              <dd class:mono={k === "version"}>{k === "creado" || k === "modificado" ? fecha(props.props[k]) : props.props[k]}</dd>
            {/if}
          {/each}
          <dt>{t("Con contraseña")}</dt>
          <dd>{props.props.clave === "true" ? t("Sí") : t("No")}</dd>
          {#if props.archivo}
            <dt>{t("Tamaño")}</dt>
            <dd class="mono">{tam(props.archivo[0])}</dd>
            <dt>{t("Carpeta")}</dt>
            <dd class="mono ruta">{props.archivo[1]}</dd>
          {/if}
        </dl>
      {/if}
      <div class="pie">
        <button type="button" class="boton" onclick={() => invocar("mostrar_en_carpeta", { ruta: p.ruta })}><FolderOpen size={14} strokeWidth={2} />{t("Mostrar en la carpeta")}</button>
      </div>
    </div>
  {:else}
    <div class="modal caja ancha">
      <div class="cab">
        <h2>{t("Ajustes")}</h2>
        <button type="button" class="ico" aria-label={t("Cerrar")} onclick={oncerrar}><X size={16} strokeWidth={1.75} /></button>
      </div>
      <div class="ajuste">
        <span class="etiqueta">{t("Tema")}</span>
        <Segmentado opciones={[{ valor: "light", icono: Sun, titulo: t("Claro") }, { valor: "dark", icono: Moon, titulo: t("Oscuro") }]} valor={ajustes.tema} onelegir={ponerTema} ancho={40} />
      </div>
      <div class="ajuste">
        <span class="etiqueta">{t("Idioma")}</span>
        <Segmentado opciones={[{ valor: "es", etiqueta: "Español" }, { valor: "en", etiqueta: "English" }]} valor={ajustes.idioma} onelegir={ponerIdioma} />
      </div>
      <div class="ajuste">
        <span class="etiqueta">{t("Fondo")}</span>
        <Segmentado
          opciones={[{ valor: "puntos", etiqueta: t("Puntos") }, { valor: "cuadricula", etiqueta: t("Cuadrícula") }, { valor: "liso", etiqueta: t("Liso") }]}
          valor={ajustes.fondo}
          onelegir={(v) => ((ajustes.fondo = v), guardar())}
        />
      </div>
      <div class="ajuste">
        <span class="etiqueta">{t("Colores de lectura")}</span>
        <Segmentado
          opciones={[{ valor: "normal", etiqueta: t("Normal") }, { valor: "sepia", etiqueta: t("Sepia") }, { valor: "noche", etiqueta: t("Noche") }, { valor: "gris", etiqueta: t("Gris") }]}
          valor={ajustes.lectura}
          onelegir={(v) => ((ajustes.lectura = v), guardar())}
        />
      </div>
      <div class="acerca">
        <img src={logo} alt="" class="logo-a" draggable="false" />
        <span class="marca logo">tuna-read<i>.</i></span>
        <p>{t("Lector de PDF rápido y bonito.")} <span class="mono">v0.1.0</span></p>
        <p class="pista">{t("Motor de PDF: PDFium (BSD).")} · <span class="marca">hecho en la cueva</span></p>
      </div>
    </div>
  {/if}
</div>

<style>
  .caja { width: 380px; padding: 20px 22px 18px; display: flex; flex-direction: column; gap: 10px; }
  .ancha { width: 460px; }
  .cab { display: flex; align-items: center; justify-content: space-between; }
  h2 { margin: 0; font-size: var(--fs-title); font-weight: 700; }
  .pista { margin: 0; color: var(--ink2); font-size: var(--fs-small); }
  .mono { font-family: var(--mono); font-size: var(--fs-small); }
  .nombre { margin: 0; font-weight: 600; word-break: break-all; }
  .error { margin: 0; color: var(--red); font-size: var(--fs-small); }
  .pie { display: flex; gap: 8px; justify-content: flex-end; margin-top: 6px; }
  dl { display: grid; grid-template-columns: max-content 1fr; gap: 7px 16px; margin: 4px 0 0; font-size: var(--fs-small); }
  dt { color: var(--ink3); }
  dd { margin: 0; word-break: break-word; }
  .ruta { color: var(--ink2); }
  .ajuste { display: flex; align-items: center; justify-content: space-between; min-height: 38px; border-bottom: 1px solid var(--line); }
  .acerca { padding-top: 10px; text-align: center; }
  .acerca p { margin: 4px 0 0; }
  .logo { font-size: 30px; }
  .logo-a { width: 56px; height: 56px; display: block; margin: 0 auto 6px; }
</style>
