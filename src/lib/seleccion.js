// Selección de texto sobre los caracteres que da PDFium (motor.rs → texto):
// tx = { t: [carácter…], r: Float32Array con 4 números por carácter, en
// puntos de vista }. Los saltos de línea vienen como "\n" con caja vacía.

const vacia = (r, i) => r[i * 4 + 2] - r[i * 4] <= 0 && r[i * 4 + 3] - r[i * 4 + 1] <= 0;

/** Carácter bajo el punto, o el más cercano (para arrastrar fuera del texto). */
export function caracterEn(tx, x, y, soloDentro = false) {
  const { r } = tx;
  let mejor = -1, dist = Infinity;
  for (let i = 0; i < tx.t.length; i++) {
    if (vacia(r, i)) continue;
    const x0 = r[i * 4], y0 = r[i * 4 + 1], x1 = r[i * 4 + 2], y1 = r[i * 4 + 3];
    if (x >= x0 && x <= x1 && y >= y0 && y <= y1) return x > (x0 + x1) / 2 ? { i, lado: 1 } : { i, lado: 0 };
    if (soloDentro) continue;
    // La distancia vertical pesa más: así se elige la línea y luego la columna.
    const dx = x < x0 ? x0 - x : x > x1 ? x - x1 : 0;
    const dy = y < y0 ? y0 - y : y > y1 ? y - y1 : 0;
    const d = dy * 4 + dx;
    if (d < dist) (dist = d), (mejor = i);
  }
  if (mejor < 0) return null;
  return { i: mejor, lado: x > (r[mejor * 4] + r[mejor * 4 + 2]) / 2 ? 1 : 0 };
}

/** ¿Hay texto justo debajo del punto? (para el cursor de texto). */
export const hayTexto = (tx, x, y) => !!caracterEn(tx, x, y, true);

/** Rectángulos de los caracteres [a, b) unidos por línea. */
export function rectsDe(tx, a, b) {
  const { r } = tx;
  const out = [];
  let cur = null;
  for (let i = a; i < b; i++) {
    // Los espacios que añade PDFium no tienen caja: no cortan la línea, el salto sí.
    if (vacia(r, i)) {
      if (tx.t[i] === "\n") cur = null;
      continue;
    }
    const q = [r[i * 4], r[i * 4 + 1], r[i * 4 + 2], r[i * 4 + 3]];
    const alto = q[3] - q[1];
    if (cur && Math.min(cur[3], q[3]) - Math.max(cur[1], q[1]) > alto * 0.4 && q[0] >= cur[0] - alto) {
      cur[0] = Math.min(cur[0], q[0]);
      cur[1] = Math.min(cur[1], q[1]);
      cur[2] = Math.max(cur[2], q[2]);
      cur[3] = Math.max(cur[3], q[3]);
    } else {
      cur = q;
      out.push(cur);
    }
  }
  return out;
}

const esLetra = (c) => /[\p{L}\p{N}_'’-]/u.test(c);

/** Palabra o línea alrededor del carácter i: [inicio, fin). */
export function palabra(tx, i) {
  let a = i, b = i + 1;
  if (!esLetra(tx.t[i])) return [a, b];
  while (a > 0 && esLetra(tx.t[a - 1])) a--;
  while (b < tx.t.length && esLetra(tx.t[b])) b++;
  return [a, b];
}

export function linea(tx, i) {
  let a = i, b = i;
  while (a > 0 && tx.t[a - 1] !== "\n") a--;
  while (b < tx.t.length && tx.t[b] !== "\n") b++;
  return [a, b];
}

/** Texto limpio de [a, b): sin guiones de partir palabra al final de línea. */
export function textoEntre(tx, a, b) {
  // PDFium marca cada salto con dos caracteres (\r\n → aquí \n\n): se deja uno.
  return tx.t.slice(a, b).join("").replace(/\r/g, "").replace(/\n{2}/g, "\n").replace(/-\n(?=\p{Ll})/gu, "");
}
