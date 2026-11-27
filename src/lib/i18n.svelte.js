// Textos de la interfaz. De momento solo español; el inglés llega con la fase 2.
const es = {
  "barra.minimizar": "Minimizar",
  "barra.maximizar": "Maximizar",
  "barra.restaurar": "Restaurar",
  close: "Cerrar",
};
export const t = (k) => es[k] ?? k;
