//  ███╗   ███╗██╗███████╗████████╗██╗     ██╗   ██╗
//  ████╗ ████║██║██╔════╝╚══██╔══╝██║     ╚██╗ ██╔╝
//  ██╔████╔██║██║███████╗   ██║   ██║      ╚████╔╝
//  ██║╚██╔╝██║██║╚════██║   ██║   ██║       ╚██╔╝
//  ██║ ╚═╝ ██║██║███████║   ██║   ███████╗   ██║
//  ╚═╝     ╚═╝╚═╝╚══════╝   ╚═╝   ╚══════╝   ╚═╝
//
//  Mistly Web · https://mistly.cc
//  Code : https://github.com/Mistly-MC/Mistly-Web
//  Discord : https://discord.mistly.cc
//  Contact : hi@mistly.cc
//  Misty License 1.0 : free to use, modify and share, not to sell (LICENSE.txt)
//
// Page 404 : la brume en pixels devant le « 404 ». À l'arrivée elle couvre tout puis se lève à
// moitié ; la souris (ou le doigt) l'écarte, et elle se referme doucement derrière.
(() => {
  const toile = document.querySelector(".nf-mist"), zone = document.querySelector(".nf"), signe = document.querySelector(".nf-sign");
  const g = toile && toile.getContext("2d");
  if (!g) return;
  const CASE = 10, PAS = 60; // taille d'un pixel de brume, ms entre deux images
  const fixe = matchMedia("(prefers-reduced-motion: reduce)");
  let cols = 0, rows = 0, haut = 0, bas = 0, vide, image, teinte = [214, 226, 250];

  // bruit de valeur, lissé
  const h = (x, y) => { let n = Math.imul(x, 374761393) + Math.imul(y, 668265263); n = Math.imul(n ^ (n >>> 13), 1274126177); return ((n ^ (n >>> 16)) >>> 0) / 4294967296; };
  const l = (t) => t * t * (3 - 2 * t);
  const bruit = (x, y) => {
    const i = Math.floor(x), j = Math.floor(y), u = l(x - i), v = l(y - j);
    const a = h(i, j), b = h(i + 1, j), c = h(i, j + 1), d = h(i + 1, j + 1);
    return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v;
  };

  const couleur = () => { teinte = getComputedStyle(zone).getPropertyValue("--mist").trim().split(/\s+/).map(Number); };
  const taille = () => {
    const r = zone.getBoundingClientRect(), s = signe.getBoundingClientRect();
    cols = toile.width = Math.ceil(r.width / CASE);
    rows = toile.height = Math.ceil(r.height / CASE);
    haut = (s.top - r.top) / CASE;
    bas = (s.bottom - r.top) / CASE;
    vide = new Float32Array(cols * rows);
    image = g.createImageData(cols, rows);
  };

  const debut = performance.now();
  const dessiner = (t) => {
    const leve = fixe.matches ? 1 : Math.min(1, (t - debut) / 2600), voile = (1 - l(leve)) * 0.75, d = image.data;
    const milieu = haut + (bas - haut) * 0.72, demi = (bas - haut) * 0.62;
    for (let y = 0, k = 0; y < rows; y++) {
      // la nappe : la plus épaisse au pied des chiffres
      const nappe = Math.max(0, 1 - Math.abs(y - milieu) / demi);
      for (let x = 0; x < cols; x++, k++) {
        const n = bruit(x / 15 + t / 5200, y / 5) * 0.65 + bruit(x / 6 - t / 7000, y / 2.6 + 40) * 0.35;
        let a = (n - 0.34) * 2.1 * nappe + voile * nappe * 1.4;
        a = Math.max(0, Math.min(0.92, a)) * (1 - vide[k]);
        vide[k] *= 0.982;
        const p = k * 4;
        d[p] = teinte[0]; d[p + 1] = teinte[1]; d[p + 2] = teinte[2];
        d[p + 3] = Math.round(a * 6) / 6 * 255; // des paliers, comme le paysage
      }
    }
    g.putImageData(image, 0, 0);
  };

  const ecarter = (e) => {
    const r = zone.getBoundingClientRect(), cx = (e.clientX - r.left) / CASE, cy = (e.clientY - r.top) / CASE, R = 11;
    for (let y = Math.max(0, Math.floor(cy - R)); y < Math.min(rows, cy + R); y++)
      for (let x = Math.max(0, Math.floor(cx - R)); x < Math.min(cols, cx + R); x++) {
        const f = 1 - Math.hypot(x - cx, y - cy) / R;
        if (f > 0) vide[y * cols + x] = Math.max(vide[y * cols + x], Math.min(1, f * 1.8));
      }
    if (fixe.matches) dessiner(debut);
  };

  let dernier = 0, visible = true;
  const boucle = (t) => {
    if (fixe.matches) return;
    if (visible && t - dernier >= PAS) { dernier = t; dessiner(t); }
    requestAnimationFrame(boucle);
  };
  couleur(); taille(); dessiner(debut);
  requestAnimationFrame(boucle);
  zone.addEventListener("pointermove", ecarter, { passive: true });
  zone.addEventListener("pointerdown", ecarter, { passive: true });
  new ResizeObserver(() => { taille(); dessiner(performance.now()); }).observe(zone);
  new IntersectionObserver((v) => { visible = v[0].isIntersecting; }).observe(zone);
  new MutationObserver(couleur).observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });
  matchMedia("(prefers-color-scheme: light)").addEventListener("change", couleur);
  fixe.addEventListener("change", () => requestAnimationFrame(boucle));
})();
