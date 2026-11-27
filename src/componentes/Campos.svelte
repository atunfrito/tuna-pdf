<script>
  // Campos de formulario de una página, encima de la hoja: se escriben y se
  // marcan aquí y PDFium los guarda en el documento.
  import { cambiar } from "../lib/pdf.svelte.js";

  let { p, pagina, campos, esc, x, y } = $props();

  function poner(c, valor, marcado = false) {
    if (c.tipo === "texto" && valor === c.valor) return;
    cambiar(p, "poner_campo", { p: pagina, i: c.i, valor, marcado }, { pagina });
  }
</script>

{#each campos as c (c.i)}
  {@const estilo = `left:${x + c.r[0] * esc}px; top:${y + c.r[1] * esc}px; width:${(c.r[2] - c.r[0]) * esc}px; height:${(c.r[3] - c.r[1]) * esc}px; font-size:${Math.max(9, Math.min(16, (c.r[3] - c.r[1]) * esc * 0.62))}px`}
  {#if c.tipo === "texto"}
    {#if c.multilinea}
      <textarea class="campo-pdf" style={estilo} value={c.valor} disabled={c.solo_lectura} onblur={(e) => poner(c, e.target.value)} onpointerdown={(e) => e.stopPropagation()}></textarea>
    {:else}
      <input
        class="campo-pdf"
        style={estilo}
        value={c.valor}
        disabled={c.solo_lectura}
        onblur={(e) => poner(c, e.target.value)}
        onkeydown={(e) => e.key === "Enter" && e.target.blur()}
        onpointerdown={(e) => e.stopPropagation()}
      />
    {/if}
  {:else if c.tipo === "casilla" || c.tipo === "radio"}
    <button
      type="button"
      class="marca-pdf"
      style={estilo}
      aria-label={c.nombre}
      aria-pressed={c.marcado}
      disabled={c.solo_lectura || (c.tipo === "radio" && c.marcado)}
      onpointerdown={(e) => e.stopPropagation()}
      onclick={() => poner(c, "", !c.marcado)}
    ></button>
  {:else if c.tipo === "lista"}
    <select class="campo-pdf" style={estilo} value={c.valor} disabled={c.solo_lectura} onchange={(e) => poner(c, e.target.value)} onpointerdown={(e) => e.stopPropagation()}>
      {#each c.opciones as o}<option value={o}>{o}</option>{/each}
    </select>
  {/if}
{/each}

<style>
  .campo-pdf {
    position: absolute; z-index: 3; margin: 0; padding: 0 3px; border: 0; border-radius: 2px; outline: none;
    background: rgba(27, 26, 25, 0.045); color: #1b1a19; font-family: Helvetica, Arial, sans-serif; resize: none;
    box-shadow: inset 0 -1px 0 rgba(27, 26, 25, 0.25); transition: background-color .15s, box-shadow .15s;
  }
  .campo-pdf:hover { background: rgba(27, 26, 25, 0.07); }
  .campo-pdf:focus { background: #fff; box-shadow: 0 0 0 1.5px #1b1a19; }
  .campo-pdf:disabled { background: transparent; box-shadow: none; }
  textarea.campo-pdf { padding: 2px 3px; line-height: 1.25; }
  .marca-pdf { position: absolute; z-index: 3; padding: 0; border: 0; border-radius: 2px; background: transparent; cursor: pointer; }
  .marca-pdf:hover { background: rgba(27, 26, 25, 0.08); }
  /* Encima de un campo de texto, el valor que pinta PDFium queda tapado por el input. */
  input.campo-pdf, textarea.campo-pdf, select.campo-pdf { background-color: #fff; }
</style>
