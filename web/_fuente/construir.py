# Genera web/index.html (inglés) y web/es/index.html (español) desde plantilla.html.
# En la plantilla, {{texto en inglés||texto en español}}; @/ es la raíz de la web.
import hashlib, json, os, re, urllib.request

AQUI = os.path.dirname(os.path.abspath(__file__))
WEB = os.path.dirname(AQUI)

TF = {
    "en": {"verbos": ["Sign it", "Mark it up", "Reorder it", "Redact it", "Lock it"], "coma": "."},
    "es": {"verbos": ["Fírmalo", "Anótalo", "Ordénalo", "Táchalo", "Protégelo"], "coma": ","},
}
# La 0.1.0 no lleva el párrafo «**En español:**» en sus notas.
FRASES = {("v0.1.0", "es"): "Primera versión: leer, anotar, organizar, tachar, proteger y firmar"}

# Última versión publicada, leída de GitHub al construir: así la web sale ya con
# la versión, la novedad y los enlaces buenos, sin esperar al JS (que los repasa
# por si se publica algo sin volver a construir). Sin red, se queda lo de la plantilla.
def ultima():
    try:
        req = urllib.request.Request("https://api.github.com/repos/atunfrito/tuna-pdf/releases?per_page=10", headers={"User-Agent": "tuna-pdf-web"})
        rs = [r for r in json.load(urllib.request.urlopen(req, timeout=15)) if not r["draft"] and not r["prerelease"]]
        global VERSIONES
        VERSIONES = rs
        return rs[0] if rs else None
    except Exception as e:
        print("sin datos de GitHub:", e)
        return None

def novedad(md, lang):
    # Igual que novedad() en web.js
    ps = [p.strip() for p in re.split(r"\r?\n\s*\r?\n", md) if p.strip() and not p.strip().startswith(">")]
    p = next((x for x in ps if re.match(r"^\*\*En español:?\*\*", x, re.I)), None) if lang == "es" else (ps[0] if ps else None)
    if not p: return ""
    p = re.sub(r"^\*\*[^*]+\*\*:?\s*", "", p)
    p = re.sub(r"[*_`]", "", p)
    p = re.sub(r"\[([^\]]+)\]\([^)]*\)", r"\1", p)
    p = re.split(r"(?<=[.!?])\s", p)[0]
    p = re.sub(r"[.:]\s*$", "", p)
    if len(p) > 72: p = re.sub(r"\s+\S*$", "", p[:72]) + "…"
    return p if p.startswith("tuna-") else p[:1].upper() + p[1:]

VERSIONES = []
ULT = ultima()

MESES = {"en": "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split(), "es": "ene feb mar abr may jun jul ago sep oct nov dic".split()}

def lista_versiones(lang):
    # Las últimas versiones con su fecha y la frase de la novedad (sección «Siempre mejorando»).
    filas = []
    for r in VERSIONES[:4]:
        a, m, d = r["published_at"][:10].split("-")
        fecha = f"{MESES[lang][int(m) - 1]} {int(d)}, {a}" if lang == "en" else f"{int(d)} {MESES[lang][int(m) - 1]} {a}"
        nov = (FRASES.get((r["tag_name"], lang)) or novedad(r.get("body") or "", lang)).replace("&", "&amp;").replace("<", "&lt;")
        filas.append(f'<a class="version" href="{r["html_url"]}" target="_blank" rel="noopener"><b class="num">{r["tag_name"]}</b><time datetime="{r["published_at"][:10]}">{fecha}</time><span>{nov}</span><svg class="i" viewBox="0 0 24 24"><path d="M7 17 17 7M7 7h10v10"/></svg></a>')
    return "\n".join(filas)

def con_ultima(s, lang):
    if not ULT: return s
    v = ULT["tag_name"].lstrip("v")
    s = re.sub(r"(<span data-version>)[^<]*(</span>)", rf"\g<1>{v}\2", s)
    nov = novedad(ULT.get("body") or "", lang)
    if nov:
        nov = nov.replace("&", "&amp;").replace("<", "&lt;")
        s = re.sub(r"(<span data-novedad>)[^<]*(</span>)", lambda m: m.group(1) + nov + m.group(2), s)
    exe = next((a for a in ULT["assets"] if a["name"].endswith("setup.exe")), None)
    zip_ = next((a for a in ULT["assets"] if a["name"].endswith("portable.zip")), None)
    if exe:
        s = re.sub(r'href="[^"]*"(\s+data-descarga)', rf'href="{exe["browser_download_url"]}"\1', s)
        peso = f'{exe["size"] / 1048576:.1f}'.replace(".", TF[lang]["coma"]) + " MB"
        s = re.sub(r"(<span data-peso>)[^<]*(</span>)", rf"\g<1>{peso}\2", s)
    if zip_:
        s = re.sub(r'href="[^"]*"(\s+data-portable)', rf'href="{zip_["browser_download_url"]}"\1', s)
    return s

def hacer(lang, raiz, destino):
    s = open(os.path.join(AQUI, "plantilla.html"), encoding="utf-8").read()
    k = 0 if lang == "en" else 1
    s = re.sub(r"\{\{(.*?)\|\|(.*?)\}\}", lambda m: m.group(1 + k), s, flags=re.S)
    s = s.replace("@TF", json.dumps(TF[lang], ensure_ascii=False))
    # Sello de versión en el CSS y el JS: cambia cuando cambia su contenido, así nadie se queda con uno viejo en caché
    for f in ("estilo.css", "web.js"):
        v = hashlib.sha1(open(os.path.join(WEB, f), "rb").read()).hexdigest()[:8]
        s = s.replace(f'"@/{f}"', f'"@/{f}?v={v}"')
    s = s.replace("@/", raiz)
    s = con_ultima(s, lang)
    s = s.replace("@VERSIONES", lista_versiones(lang))
    if not VERSIONES:  # sin red: fuera la sección entera
        s = re.sub(r"<!-- versiones -->.*?<!-- /versiones -->", "", s, flags=re.S)
    assert "{{" not in s and "||" not in s.split("<script")[0], "quedan marcas sin traducir"
    os.makedirs(os.path.dirname(destino), exist_ok=True)
    open(destino, "w", encoding="utf-8", newline="\n").write(s)
    print("ok", os.path.relpath(destino, WEB))

hacer("en", "", os.path.join(WEB, "index.html"))
hacer("es", "../", os.path.join(WEB, "es", "index.html"))
