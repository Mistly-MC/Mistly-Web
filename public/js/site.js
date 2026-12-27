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
// Petites améliorations côté navigateur. Tout le contenu est rendu par le serveur Rust :
// sans ce script, le site reste entièrement utilisable.
(() => {
  const reduce = matchMedia("(prefers-reduced-motion: reduce)").matches;
  // Les décorations attendent que la page soit chargée et le navigateur tranquille
  const calme = f => {
    const plusTard = () => ("requestIdleCallback" in window ? requestIdleCallback(f, { timeout: 1500 }) : setTimeout(f, 200));
    document.readyState === "complete" ? plusTard() : addEventListener("load", plusTard, { once: true });
  };
  const HEADER_OFFSET = 80; // même valeur que scroll-padding-top dans base.css

  // Barre de navigation opaque dès qu'on a défilé
  const nav = document.querySelector(".nav");
  const onScroll = () => nav && nav.classList.toggle("scrolled", scrollY > 8);
  addEventListener("scroll", onScroll, { passive: true });
  onScroll();

  // Barre trop étroite pour ses liens (langues aux mots longs : polonais, russe, ukrainien…) :
  // menu burger, comme sous 1100 px, au lieu de pousser le drapeau hors de la barre
  const navIn = nav && nav.querySelector(".nav-in");
  if (navIn) {
    const deborde = () => navIn.scrollWidth > navIn.clientWidth + 1;
    // d'abord des liens plus serrés, puis le burger si ça ne tient toujours pas
    const ajuster = () => {
      nav.classList.remove("serre", "dense");
      if (deborde()) nav.classList.add("dense");
      if (deborde()) nav.classList.add("serre");
    };
    ajuster();
    addEventListener("resize", ajuster, { passive: true });
    // les polices arrivent après le premier calcul : les largeurs changent
    document.fonts && document.fonts.ready.then(ajuster);
  }

  // ---------- Saison : neige en décembre, lucioles orange en octobre (voir base.css) ----------
  const saison = document.documentElement.dataset.season;
  if ((saison === "xmas" || saison === "halloween") && !reduce) {
    const c = document.createElement("canvas");
    c.className = "season-fx";
    c.setAttribute("aria-hidden", "true");
    document.body.appendChild(c);
    const ctx = c.getContext("2d");
    const neige = saison === "xmas";
    let L = 0, H = 0, dpr = 1, parts = [];
    const taille = () => {
      dpr = Math.min(devicePixelRatio || 1, 2);
      L = innerWidth; H = innerHeight;
      c.width = L * dpr; c.height = H * dpr;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      // peu de particules : léger même sur un vieux PC
      const n = Math.round(Math.min(90, (L * H) / (neige ? 16000 : 40000)));
      parts = Array.from({ length: n }, () => ({
        x: Math.random() * L, y: Math.random() * H,
        r: neige ? 0.8 + Math.random() * 2.2 : 1 + Math.random() * 1.6,
        v: neige ? 0.25 + Math.random() * 0.7 : 0.1 + Math.random() * 0.25,
        p: Math.random() * Math.PI * 2,
      }));
    };
    addEventListener("resize", taille);
    let dernier = 0;
    const image = (t) => {
      requestAnimationFrame(image);
      // ~30 images par seconde, et rien quand l'onglet est caché
      if (document.hidden || t - dernier < 33) return;
      dernier = t;
      ctx.clearRect(0, 0, L, H);
      const clair = document.documentElement.dataset.theme === "light" ||
        (!document.documentElement.dataset.theme && matchMedia("(prefers-color-scheme: light)").matches);
      for (const q of parts) {
        q.p += neige ? 0.01 : 0.02;
        if (neige) {
          q.y += q.v; q.x += Math.sin(q.p) * 0.35;
          if (q.y > H + 4) { q.y = -4; q.x = Math.random() * L; }
          ctx.fillStyle = clair ? "rgba(120,140,190,.45)" : "rgba(255,255,255,.75)";
        } else {
          q.y -= q.v; q.x += Math.sin(q.p) * 0.4;
          if (q.y < -4) { q.y = H + 4; q.x = Math.random() * L; }
          const a = 0.35 + 0.35 * Math.sin(q.p * 2);
          ctx.fillStyle = clair ? `rgba(196,86,15,${a * 0.7})` : `rgba(255,154,74,${a})`;
        }
        ctx.beginPath();
        ctx.arc(q.x, q.y, q.r, 0, Math.PI * 2);
        ctx.fill();
      }
    };
    calme(() => { taille(); requestAnimationFrame(image); });
  }

  // ---------- Noël : de la glace (voir base.css, .glace) ----------
  // Les boutons, les cartes et la barre deviennent des blocs de glace : arêtes givrées lumineuses
  // (CSS), et par-dessus un dessin propre à chaque bloc : de fines facettes cristallines, du givre
  // qui pousse dans un ou deux coins. Au fond de la page, un réseau de lignes de cristal à peine
  // visible. Au survol, une lueur suit le curseur sous la glace et elle se fissure depuis le point
  // où la souris est entrée (pas sur les boutons, ni avec les animations réduites). Le dessin
  // passe derrière le texte (base.css) : la décoration ne gêne jamais la lecture.
  if (saison === "xmas") {
    const CIBLES = ".nav-in, .btn, .dl-card, .pn-card, .hero-shot, .pn-barre, .foot, .shop-tile, .shop-feat, .menu";
    const SVG = "http://www.w3.org/2000/svg";
    const hasard = (a, b) => a + Math.random() * (b - a);
    // Givre : des branches qui partent d'un coin et se divisent (comme sur une vitre gelée)
    const givre = (x, y, angle, long, prof, d) => {
      const x2 = x + Math.cos(angle) * long, y2 = y + Math.sin(angle) * long;
      d.push(`M${x.toFixed(1)} ${y.toFixed(1)}L${x2.toFixed(1)} ${y2.toFixed(1)}`);
      if (prof <= 0 || long < 3) return;
      // petites aiguilles le long de la branche
      for (let k = 1; k <= 3; k++) {
        const t = k / 4, px = x + (x2 - x) * t, py = y + (y2 - y) * t, l = long * hasard(0.18, 0.32);
        for (const s of [-1, 1]) {
          const a = angle + s * hasard(0.7, 1.1);
          d.push(`M${px.toFixed(1)} ${py.toFixed(1)}l${(Math.cos(a) * l).toFixed(1)} ${(Math.sin(a) * l).toFixed(1)}`);
        }
      }
      givre(x2, y2, angle + hasard(-0.6, -0.25), long * hasard(0.5, 0.68), prof - 1, d);
      givre(x2, y2, angle + hasard(0.25, 0.6), long * hasard(0.5, 0.68), prof - 1, d);
    };
    const dessiner = (L, H, petit) => {
      const facettes = [], cristal = [];
      if (!petit) {
        // facettes : quelques lignes fines entre des points des bords, et une fissure
        const bord = () => {
          const c = Math.floor(Math.random() * 4);
          return c === 0 ? [hasard(0, L), 0] : c === 1 ? [L, hasard(0, H)] : c === 2 ? [hasard(0, L), H] : [0, hasard(0, H)];
        };
        for (let k = 0; k < Math.min(5, 2 + L / 220); k++) {
          const [a, b] = [bord(), bord()];
          const m = [hasard(L * 0.2, L * 0.8), hasard(H * 0.2, H * 0.8)];
          facettes.push(`M${a[0].toFixed(1)} ${a[1].toFixed(1)}L${m[0].toFixed(1)} ${m[1].toFixed(1)}L${b[0].toFixed(1)} ${b[1].toFixed(1)}`);
        }
      }
      // givre dans un coin du haut (parfois les deux), petit pour ne pas couvrir le texte
      const coins = [[0, 0, 0.5], [L, 0, Math.PI - 0.5]];
      const n = petit ? 1 : Math.random() < 0.35 ? 2 : 1;
      for (const [x, y, a] of coins.sort(() => Math.random() - 0.5).slice(0, n)) {
        const taille = Math.min(petit ? 12 : 30, H * 0.35, L * 0.12);
        for (let b = 0; b < 3; b++) givre(x, y, a + (b - 1) * 0.42 + hasard(-0.12, 0.12), taille * hasard(0.55, 1), petit ? 1 : 2, cristal);
      }
      return { facettes: facettes.join(""), cristal: cristal.join("") };
    };
    const glacer = (el, r) => {
      if (el.querySelector(":scope > .glace-dessin")) return;
      if (r.width < 40 || r.height < 20) return;
      el.classList.add("glace");
      const petit = el.classList.contains("btn") || r.height < 70;
      const L = Math.round(r.width), H = Math.round(r.height);
      const { facettes, cristal } = dessiner(L, H, petit);
      const svg = document.createElementNS(SVG, "svg");
      svg.setAttribute("class", "glace-dessin");
      svg.setAttribute("aria-hidden", "true");
      svg.setAttribute("viewBox", `0 0 ${L} ${H}`);
      svg.setAttribute("preserveAspectRatio", "none");
      svg.innerHTML = `<path class="facettes" d="${facettes}"/><path class="cristal" d="${cristal}"/>`;
      svg.dataset.l = L;
      svg.dataset.h = H;
      el.prepend(svg);
      if (reduce) return;
      // un bouton éclate comme une vitre ; une carte se fissure
      const bouton = el.classList.contains("btn");
      el.addEventListener("pointerenter", (e) => e.pointerType === "mouse" && (bouton ? briser : fissurer)(el, svg, e));
      el.addEventListener("pointerleave", () => fondre(svg));
    };
    // Fissure : depuis le point d'entrée de la souris, des branches brisées qui rayonnent (avec
    // de petites ramifications) et quelques arcs entre elles, comme une vitre qui reçoit un choc.
    // Chaque trait se dessine du centre vers le bord ; à la sortie, la glace se « referme ».
    const fissurer = (el, svg, e) => {
      const b = el.getBoundingClientRect();
      const L = +svg.dataset.l, H = +svg.dataset.h;
      const x0 = ((e.clientX - b.left) / b.width) * L, y0 = ((e.clientY - b.top) / b.height) * H;
      const petit = el.classList.contains("btn") || H < 70;
      const R = petit ? Math.min(30, H * 0.9) : Math.min(170, Math.max(L, H) * 0.32);
      const dedans = (x, y) => x >= 1 && y >= 1 && x <= L - 1 && y <= H - 1;
      const n = petit ? 4 : 6 + Math.floor(Math.random() * 3);
      const traits = [], fins = [], rayons = [];
      const branche = (x, y, a, long, pas, sortie, fin) => {
        let d = `M${x.toFixed(1)} ${y.toFixed(1)}`, fait = 0;
        const points = [];
        while (fait < long) {
          a += hasard(-0.32, 0.32);
          const l = Math.min(hasard(pas * 0.6, pas * 1.4), long - fait);
          const nx = x + Math.cos(a) * l, ny = y + Math.sin(a) * l;
          if (!dedans(nx, ny)) break;
          x = nx; y = ny; fait += l;
          d += `L${x.toFixed(1)} ${y.toFixed(1)}`;
          points.push([x, y, a, fait]);
        }
        if (points.length) sortie.push(d);
        if (!fin) for (const [px, py, pa, pf] of points)
          if (pf > long * 0.25 && Math.random() < 0.3)
            branche(px, py, pa + (Math.random() < 0.5 ? -1 : 1) * hasard(0.5, 0.9), (long - pf) * hasard(0.35, 0.6), pas * 0.7, fins, true);
        return points;
      };
      // entrée par un bord : les branches s'ouvrent en éventail vers l'intérieur du bloc
      const auBord = Math.min(x0, y0, L - x0, H - y0) < Math.min(L, H) * 0.18;
      const versCentre = Math.atan2(H / 2 - y0, L / 2 - x0);
      for (let k = 0; k < n; k++) {
        const a = auBord
          ? versCentre + ((k + 0.5) / n - 0.5) * 2.7 + hasard(-0.15, 0.15)
          : (k / n) * Math.PI * 2 + hasard(-0.35, 0.35);
        rayons.push(branche(x0, y0, a, R * hasard(0.55, 1), petit ? 5 : 11, traits, petit));
      }
      // arcs : relient deux branches voisines à mi-longueur (la toile d'araignée d'un impact)
      if (!petit) for (const t of [0.3, 0.6]) for (let k = 0; k < n; k++) {
        const p = rayons[k], q = rayons[(k + 1) % n];
        if (!p.length || !q.length || Math.random() < 0.35) continue;
        const a = p[Math.min(p.length - 1, Math.floor(p.length * t))], c = q[Math.min(q.length - 1, Math.floor(q.length * t))];
        const mx = (a[0] + c[0]) / 2 + hasard(-4, 4), my = (a[1] + c[1]) / 2 + hasard(-4, 4);
        fins.push(`M${a[0].toFixed(1)} ${a[1].toFixed(1)}L${mx.toFixed(1)} ${my.toFixed(1)}L${c[0].toFixed(1)} ${c[1].toFixed(1)}`);
      }
      const g = document.createElementNS(SVG, "g");
      g.setAttribute("class", "fissures");
      g.innerHTML = `<circle class="impact" cx="${x0.toFixed(1)}" cy="${y0.toFixed(1)}" r="${petit ? 2 : 3.5}"/>` +
        traits.map((d) => `<path class="fissure" pathLength="1" d="${d}"/>`).join("") +
        fins.map((d) => `<path class="fissure fine" pathLength="1" d="${d}"/>`).join("");
      // une seule fissure à la fois : la précédente fond
      fondre(svg);
      svg.append(g);
      requestAnimationFrame(() => requestAnimationFrame(() => g.querySelectorAll(".fissure").forEach((f) => f.classList.add("ouverte"))));
    };
    // Vitre brisée : des rayons partent du point d'impact jusqu'au-delà des bords, coupés par des
    // anneaux irréguliers ; chaque case entre deux rayons et deux anneaux devient un éclat (teinte
    // au hasard), poussé un peu vers l'extérieur et tourné d'un rien. Le tout est découpé à la forme
    // du bouton (coins arrondis compris) ; le texte reste au-dessus.
    let numero = 0;
    const briser = (el, svg, e) => {
      const b = el.getBoundingClientRect();
      const L = +svg.dataset.l, H = +svg.dataset.h;
      const x0 = ((e.clientX - b.left) / b.width) * L, y0 = ((e.clientY - b.top) / b.height) * H;
      const loin = Math.hypot(Math.max(x0, L - x0), Math.max(y0, H - y0)) * 1.3;
      const n = 8 + Math.floor(Math.random() * 4);
      const anneaux = [hasard(0.07, 0.12), hasard(0.2, 0.28), hasard(0.4, 0.55), 1].map((r) => r * loin);
      // rayons : un point par anneau, un peu décalé (une cassure n'est jamais droite)
      const debut = hasard(0, Math.PI * 2);
      const rayons = Array.from({ length: n }, (_, k) => {
        const a0 = debut + (k / n) * Math.PI * 2 + hasard(-0.22, 0.22);
        return anneaux.map((r, i) => {
          const a = a0 + (i ? hasard(-0.12, 0.12) : 0);
          return [x0 + Math.cos(a) * r, y0 + Math.sin(a) * r];
        });
      });
      const pt = (p) => `${p[0].toFixed(1)},${p[1].toFixed(1)}`;
      const sortes = ["clair", "vif", "sombre", "pale", "clair", "pale"];
      let eclats = "";
      for (let k = 0; k < n; k++) {
        const p = rayons[k], q = rayons[(k + 1) % n];
        for (let i = -1; i < anneaux.length - 1; i++) {
          // le cœur : des petits triangles autour de l'impact
          const poly = i < 0 ? [[x0, y0], p[0], q[0]] : [p[i], p[i + 1], q[i + 1], q[i]];
          const cx = poly.reduce((s, v) => s + v[0], 0) / poly.length, cy = poly.reduce((s, v) => s + v[1], 0) / poly.length;
          const d = Math.hypot(cx - x0, cy - y0) || 1;
          // les éclats s'écartent nettement (plus loin du centre = plus loin), et rétrécissent un
          // peu : on voit le fond entre eux, comme une vitre vraiment cassée
          const pousse = (i + 2) * hasard(0.9, 1.5);
          const dx = ((cx - x0) / d) * pousse, dy = ((cy - y0) / d) * pousse;
          const tour = hasard(-2.5, 2.5) * (i < 1 ? 1.6 : 1);
          const sorte = sortes[Math.floor(Math.random() * sortes.length)];
          eclats += `<polygon class="eclat ${sorte}" points="${poly.map(pt).join(" ")}" data-t="translate(${dx.toFixed(2)}px,${dy.toFixed(2)}px) rotate(${tour.toFixed(2)}deg) scale(${hasard(0.9, 0.95).toFixed(3)})"/>`;
        }
      }
      const rayon = parseFloat(getComputedStyle(el).borderTopLeftRadius) || 0;
      const id = `vitre-${++numero}`;
      const g = document.createElementNS(SVG, "g");
      g.setAttribute("class", "eclats");
      g.setAttribute("clip-path", `url(#${id})`);
      g.innerHTML = `<clipPath id="${id}"><rect width="${L}" height="${H}" rx="${Math.min(rayon, H / 2)}"/></clipPath><rect class="trou" width="${L}" height="${H}"/>${eclats}`;
      fondre(svg);
      svg.append(g);
      requestAnimationFrame(() => requestAnimationFrame(() => {
        g.classList.add("ouverts");
        g.querySelectorAll(".eclat").forEach((f) => { f.style.transform = f.dataset.t; });
      }));
    };
    const fondre = (svg) => svg.querySelectorAll(".fissures:not(.part), .eclats:not(.part)").forEach((g) => {
      g.classList.add("part");
      g.querySelectorAll(".fissure, .impact").forEach((f) => f.classList.add("fond"));
      setTimeout(() => g.remove(), 950);
    });
    // Fond : un réseau de cristal (triangles), très léger, fixe derrière la page
    const reseau = () => {
      const L = 1600, H = 1000, pas = 120, pts = [];
      for (let y = -pas; y <= H + pas; y += pas)
        for (let x = -pas; x <= L + pas; x += pas) pts.push([x + hasard(-40, 40), y + hasard(-40, 40)]);
      const cols = Math.round((L + 2 * pas) / pas) + 1;
      let d = "";
      pts.forEach((p, k) => {
        // une partie des liens seulement : le réseau reste ouvert, comme des arêtes de cristal
        const droite = pts[k + 1], bas = pts[k + cols], diag = pts[k + cols + 1];
        for (const q of [droite, bas, diag]) if (q && (k + 1) % cols && Math.random() < 0.42)
          d += `M${p[0].toFixed(0)} ${p[1].toFixed(0)}L${q[0].toFixed(0)} ${q[1].toFixed(0)}`;
      });
      const svg = document.createElementNS(SVG, "svg");
      svg.setAttribute("class", "glace-reseau");
      svg.setAttribute("aria-hidden", "true");
      svg.setAttribute("viewBox", `0 0 ${L} ${H}`);
      svg.setAttribute("preserveAspectRatio", "xMidYMid slice");
      svg.innerHTML = `<path d="${d}"/>`;
      document.body.prepend(svg);
    };
    // Chaque bloc gèle quand il approche de l'écran, avec les mesures données par l'observateur :
    // rien n'est dessiné d'un coup au chargement, et la page n'est pas remesurée bloc par bloc.
    const io = new IntersectionObserver((entrees) => {
      const proches = entrees.filter((e) => e.isIntersecting).map((e) => [e.target, e.boundingClientRect, getComputedStyle(e.target).position === "static"]);
      for (const [el, r, statique] of proches) {
        io.unobserve(el);
        if (statique) el.style.position = "relative";
        glacer(el, r);
      }
    }, { rootMargin: "250px" });
    const tout = (racine) => racine.querySelectorAll?.(CIBLES).forEach((el) => io.observe(el));
    const lancer = () => {
      reseau();
      tout(document);
      new MutationObserver((ms) => {
        for (const m of ms) for (const n of m.addedNodes) {
          if (n.nodeType !== 1 || n.classList?.contains("glace-dessin")) continue;
          if (n.matches(CIBLES)) io.observe(n);
          tout(n);
        }
      }).observe(document.body, { childList: true, subtree: true });
    };
    calme(lancer);
  }

  // ---------- ASCII qui bouge ----------
  const MONO = '"Geist Mono", ui-monospace, Menlo, Consolas, monospace';
  // Bruit de valeur 2D lissé, puis fractal (3 octaves)
  const hash = (x, y) => {
    let h = (x * 374761393 + y * 668265263) ^ 0x5bd1e995;
    h = Math.imul(h ^ (h >>> 13), 1274126177);
    return ((h ^ (h >>> 16)) >>> 0) / 4294967295;
  };
  const smooth = t => t * t * (3 - 2 * t);
  const noise = (x, y) => {
    const xi = Math.floor(x), yi = Math.floor(y), xf = smooth(x - xi), yf = smooth(y - yi);
    const a = hash(xi, yi), b = hash(xi + 1, yi), c = hash(xi, yi + 1), d = hash(xi + 1, yi + 1);
    return a + (b - a) * xf + (c - a) * yf + (a - b - c + d) * xf * yf;
  };
  const fbm = (x, y) => noise(x, y) * 0.55 + noise(x * 2.1, y * 2.1) * 0.3 + noise(x * 4.3, y * 4.3) * 0.15;
  const RAMP = " .,-~:;=+*";
  // Couleur des caractères ASCII selon le thème (clairs sur la nuit, bleu foncé sur le thème clair)
  const asciiRGB = () => getComputedStyle(document.documentElement).getPropertyValue("--ascii-rgb").trim() || "206 218 245";
  // Anime `draw(t)` à environ `fps` images par seconde, seulement quand l'élément est visible et
  // l'onglet ouvert ; une seule image si les animations sont coupées.
  const animate = (el, draw, fps = 12) => {
    let visible = true, last = 0;
    if ("IntersectionObserver" in window) new IntersectionObserver(e => { visible = e[0].isIntersecting; }).observe(el);
    draw(performance.now() / 1000);
    if (reduce) return;
    const loop = now => {
      requestAnimationFrame(loop);
      if (!visible || document.hidden || now - last < 1000 / fps) return;
      last = now;
      draw(now / 1000);
    };
    requestAnimationFrame(loop);
  };

  // Brume en caractères qui dérive par-dessus le paysage du haut de page
  const canvas = document.querySelector(".ascii-bg");
  if (canvas && canvas.getContext) {
    const g = canvas.getContext("2d");
    const SIZE = 12, LINE = 14, font = `${SIZE}px ${MONO}`;
    let cols = 0, rows = 0, cw = 7;
    const layout = () => {
      const dpr = Math.min(devicePixelRatio || 1, 2);
      canvas.width = Math.round(canvas.clientWidth * dpr);
      canvas.height = Math.round(canvas.clientHeight * dpr);
      g.setTransform(dpr, 0, 0, dpr, 0, 0);
      g.font = font;
      g.textBaseline = "top";
      cw = g.measureText("M").width || 7;
      cols = Math.ceil(canvas.clientWidth / cw) + 1;
      rows = Math.ceil(canvas.clientHeight / LINE) + 1;
    };
    const draw = t => {
      const tint = asciiRGB();
      g.clearRect(0, 0, canvas.width, canvas.height);
      const buckets = Array.from({ length: 8 }, () => []);
      for (let r = 0; r < rows; r++) {
        const y = r / rows;
        // Deux bancs de brume : un au-dessus des montagnes, un plus épais au pied
        const band = 0.55 * Math.exp(-(((y - 0.5) / 0.1) ** 2)) + Math.exp(-(((y - 0.8) / 0.13) ** 2));
        if (band < 0.05) continue;
        for (let c = 0; c < cols; c++) {
          const f = (fbm(c * 0.04 - t * 0.06 * (0.6 + y), r * 0.13 + t * 0.015) - 0.42) * 2.2 * band;
          if (f < 0.1) continue;
          const k = Math.min(RAMP.length - 1, Math.floor(f * RAMP.length));
          buckets[Math.min(7, Math.floor(f * 8))].push(c, r, RAMP[k]);
        }
      }
      buckets.forEach((list, i) => {
        if (!list.length) return;
        g.fillStyle = `rgb(${tint} / ${(0.08 + i * 0.07).toFixed(2)})`;
        for (let k = 0; k < list.length; k += 3) g.fillText(list[k + 2], list[k] * cw, list[k + 1] * LINE);
      });
    };
    let resizeTimer;
    addEventListener("resize", () => { clearTimeout(resizeTimer); resizeTimer = setTimeout(() => { layout(); draw(performance.now() / 1000); }, 150); });
    calme(() => (document.fonts ? document.fonts.load(font).catch(() => {}) : Promise.resolve()).then(() => {
      layout();
      animate(canvas, draw, 14);
      canvas.classList.add("on");
    }));
  }

  // ---------- Téléchargement : écran plein avec un nuage qui se forme en caractères ASCII ----------
  const dlx = document.getElementById("dlx");
  if (dlx) {
    const art = dlx.querySelector(".dlx-art");
    const g = art.getContext("2d");
    const track = dlx.querySelector(".dlx-track"), pct = dlx.querySelector(".dlx-pct"), label = dlx.querySelector(".dlx-label");
    const CW = 10, CH = 18, BAR = 28;
    // Le nuage du logo, en pixels (un pixel = deux caractères de large)
    const CLOUD = [
      "         #####          ",
      "       #########        ",
      "      ###########       ",
      "      ############ ###  ",
      "   ##################### ",
      "  #######################",
      "  #######################",
      "   ##################### ",
      "                         ",
      "     ########   ####     ",
    ];
    const NOISE = "01#%@*+=-:.";
    let parts = [], cols = 0, rows = 0, t0 = 0, raf = 0, frame0 = 0, started = false;
    const layout = () => {
      const dpr = Math.min(devicePixelRatio || 1, 2);
      art.width = innerWidth * dpr; art.height = innerHeight * dpr;
      g.setTransform(dpr, 0, 0, dpr, 0, 0);
      g.font = `bold 14px ${MONO}`;
      g.textBaseline = "top";
      cols = Math.ceil(innerWidth / CW); rows = Math.ceil(innerHeight / CH);
      // Taille du nuage : un pixel = 2 caractères sur 1 ligne, ou 4 sur 2 sur un grand écran
      const S = cols >= 120 && rows >= 44 ? 2 : 1;
      const h = CLOUD.length, w = Math.max(...CLOUD.map(l => l.length)) * 2 * S;
      const ox = Math.floor((cols - w) / 2), oy = Math.max(2, Math.floor(rows * 0.27 - (h * S) / 2));
      parts = [];
      CLOUD.forEach((line, r) => [...line].forEach((ch, c) => {
        if (ch !== "#") return;
        for (let k = 0; k < 2 * S; k++) for (let m = 0; m < S; m++) {
          const i = parts.length;
          parts.push({
            tx: ox + (c * 2 * S) + k, ty: oy + r * S + m,
            sx: Math.random() * cols, sy: -2 - Math.random() * rows * 0.6,
            delay: Math.random() * 0.9 + (r / h) * 0.3, dur: 0.8 + Math.random() * 0.6,
            // dessous du nuage plus sombre, barres du bas en `=`
            final: r >= 8 ? "=" : r <= 1 ? "@" : hash(c + k, r) > 0.82 ? "%" : "#",
            shade: r >= 8 ? 0.55 : 1 - r / (h * 1.6), seed: i,
          });
        }
      }));
    };
    const ease = k => 1 - Math.pow(1 - k, 3);
    const draw = now => {
      const t = (now - t0) / 1000;
      g.clearRect(0, 0, innerWidth, innerHeight);
      // Brume de fond, plus légère au centre
      g.fillStyle = "rgba(170,190,240,.10)";
      for (let r = 0; r < rows; r += 1) for (let c = 0; c < cols; c += 2) {
        const v = fbm(c * 0.05 - t * 0.12, r * 0.12 + t * 0.03);
        if (v > 0.6) g.fillText(v > 0.7 ? "~" : ".", c * CW, r * CH);
      }
      // Les caractères tombent puis se posent à leur place dans le nuage
      let posed = 0;
      for (const p of parts) {
        const k = reduce ? 1 : Math.max(0, Math.min(1, (t - p.delay) / p.dur));
        if (k <= 0) continue;
        const e = ease(k);
        const x = p.sx + (p.tx - p.sx) * e, y = p.sy + (p.ty - p.sy) * e;
        let ch, a;
        if (k < 1) {
          ch = NOISE[Math.floor(hash(p.seed, Math.floor(t * 20)) * NOISE.length)];
          a = 0.35 + k * 0.5;
        } else {
          posed++;
          // Une fois posé : une vague de lumière traverse le nuage
          const wave = Math.max(0, 1 - Math.abs(p.tx / cols - ((t * 0.35) % 1.6 - 0.3)) * 6);
          ch = hash(p.seed, Math.floor(t * 3)) > 0.985 ? "*" : p.final;
          a = Math.min(1, 0.5 + p.shade * 0.5 + wave * 0.4);
        }
        g.fillStyle = `rgba(226,234,255,${a.toFixed(2)})`;
        g.fillText(ch, x * CW, y * CH);
      }
      // Progression : suit la formation du nuage
      const prog = Math.min(1, reduce ? 1 : posed / parts.length * 0.85 + Math.min(t / 2.6, 1) * 0.15);
      const n = Math.round(prog * BAR);
      track.textContent = "[" + "#".repeat(n) + "-".repeat(BAR - n) + "]";
      pct.textContent = `${Math.round(prog * 100)}%`;
      if (prog >= 1 && !dlx.classList.contains("done")) {
        dlx.classList.add("done");
        label.textContent = "✓ " + label.dataset.started;
      }
      raf = requestAnimationFrame(draw);
    };
    const close = () => {
      dlx.classList.remove("open");
      cancelAnimationFrame(raf);
      document.documentElement.style.overflow = "";
      setTimeout(() => { dlx.hidden = true; }, 250);
    };
    const open = href => {
      const s2 = dlx.querySelector(".s2");
      s2.textContent = href.includes("linux") ? s2.dataset.linux : href.includes("portable") ? s2.dataset.portable : s2.dataset.setup;
      dlx.querySelector("#dlx-again").href = href;
      // l'avertissement SmartScreen : seulement pour les fichiers Windows
      dlx.querySelector("#dlx-warn").hidden = !/\/download\/(setup|msi|portable)/.test(href);
      dlx.classList.remove("done");
      label.textContent = label.dataset.preparing;
      dlx.hidden = false;
      document.documentElement.style.overflow = "hidden";
      requestAnimationFrame(() => dlx.classList.add("open"));
      layout();
      t0 = performance.now();
      cancelAnimationFrame(raf);
      raf = requestAnimationFrame(draw);
      dlx.querySelector("[data-dlx-close]").focus({ preventScroll: true });
      // Le fichier part pendant l'animation ; la page reste là (réponse en pièce jointe)
      setTimeout(() => {
        const frame = document.createElement("iframe");
        frame.hidden = true;
        frame.src = href;
        document.body.append(frame);
        setTimeout(() => frame.remove(), 60_000);
      }, 700);
    };
    document.addEventListener("click", e => {
      const a = e.target.closest('a[href^="/download/"]');
      if (!a || a.closest(".dlx") || e.metaKey || e.ctrlKey || e.shiftKey || e.button !== 0) return;
      e.preventDefault();
      open(a.getAttribute("href"));
    });
    dlx.querySelector("[data-dlx-close]").addEventListener("click", close);
    document.addEventListener("keydown", e => { if (e.key === "Escape" && !dlx.hidden) close(); });
    addEventListener("resize", () => { if (!dlx.hidden) layout(); });
  }

  // Le nom en lettres de blocs du pied de page : quelques blocs qui scintillent (la vague de lumière
  // est un dégradé CSS ; le texte reste d'un seul tenant, sans coutures entre les caractères)
  const name = document.querySelector(".ascii-name");
  if (name) {
    const base = name.textContent;
    animate(name, t => {
      const tick = Math.floor(t * 5);
      let i = 0;
      name.textContent = base.replace(/█/g, () => (hash(i++, tick) > 0.985 ? "▓" : "█"));
    }, 5);
  }

  // Cartes « bientôt » de la boutique : un bruit de caractères qui ondule
  const bruit = (pre, i) => {
    let cols = 0, rows = 0;
    const size = () => {
      cols = Math.ceil(pre.clientWidth / 7.2);
      rows = Math.ceil(pre.clientHeight / 13);
    };
    size();
    addEventListener("resize", size);
    animate(pre, t => {
      let out = "";
      for (let r = 0; r < rows; r++) {
        for (let c = 0; c < cols; c++) {
          const v = fbm(c * 0.09 + i * 7 + t * 0.35, r * 0.18 - t * 0.2);
          out += v > 0.62 ? "#" : v > 0.55 ? "+" : v > 0.48 ? ":" : v > 0.42 ? "." : " ";
        }
        out += "\n";
      }
      pre.textContent = out;
    }, 10);
  };
  document.querySelectorAll(".ascii-noise").forEach(bruit);

  // Patch notes : Launcher ou Mistly Client. La pastille blanche glisse vers l'autre projet, puis
  // la liste est remplacée sans recharger la page.
  const projets = document.querySelector(".projects");
  if (projets) {
    const pill = projets.querySelector(".pill");
    const placer = (a, anime) => {
      if (!anime) pill.style.transition = "none";
      pill.style.width = a.offsetWidth + "px";
      pill.style.transform = `translateX(${a.offsetLeft}px)`;
      if (!anime) { pill.offsetWidth; pill.style.transition = ""; }
    };
    const actif = () => projets.querySelector("a[aria-current]");
    if (actif()) { placer(actif(), false); projets.classList.add("slide"); }
    addEventListener("resize", () => actif() && placer(actif(), false));
    const versions = document.getElementById("versions");
    const aller = async (a, pousser) => {
      if (a === actif()) return;
      actif()?.removeAttribute("aria-current");
      a.setAttribute("aria-current", "page");
      placer(a, true);
      versions.classList.add("swapping");
      const [html] = await Promise.all([
        fetch(a.href).then(r => (r.ok ? r.text() : Promise.reject())).catch(() => null),
        new Promise(r => setTimeout(r, 380)),
      ]);
      if (!html) { location.href = a.href; return; }
      const doc = new DOMParser().parseFromString(html, "text/html");
      const barre = versions.querySelector(".pn-barre"), nb = doc.querySelector("#versions .pn-barre");
      // les filtres (après la barre des projets), la liste, et le dépôt affiché en haut
      barre.querySelector(".chips")?.replaceWith(nb?.querySelector(".chips") ?? "");
      if (!barre.querySelector(".chips") && nb?.querySelector(".chips")) barre.append(nb.querySelector(".chips"));
      while (barre.nextSibling) barre.nextSibling.remove();
      let n = nb?.nextSibling;
      while (n) { const s = n.nextSibling; barre.parentNode.append(n); n = s; }
      document.querySelector(".pn-copy .tags a")?.replaceWith(doc.querySelector(".pn-copy .tags a") ?? "");
      versions.querySelectorAll(".pn-grid .ascii-noise").forEach(bruit);
      if (pousser) history.pushState({ projet: a.href }, "", a.href);
      requestAnimationFrame(() => versions.classList.remove("swapping"));
    };
    projets.querySelectorAll("a").forEach(a => a.addEventListener("click", e => {
      if (e.metaKey || e.ctrlKey || e.shiftKey || reduce) return;
      e.preventDefault();
      aller(a, true);
    }));
    addEventListener("popstate", () => {
      const client = new URLSearchParams(location.search).get("project") === "client";
      const a = projets.querySelectorAll("a")[client ? 1 : 0];
      if (a) aller(a, false);
    });
  }

  // Effets de saison (neige, glace, lucioles) : on peut les couper ; le choix vaut pour cette
  // saison seulement (la suivante les montre de nouveau). La page est rechargée pour tout retirer.
  document.querySelectorAll("[data-season-toggle]").forEach(b => b.addEventListener("click", () => {
    const root = document.documentElement;
    try {
      if (root.dataset.season) localStorage.setItem("season-off", root.dataset.season);
      else localStorage.removeItem("season-off");
    } catch {}
    location.reload();
  }));

  // Un cookie d'un an, partagé entre mistly.cc et ses sous-domaines
  const retenir = (nom, valeur) => {
    const domaine = location.hostname.split(".").slice(-2).join(".");
    const partage = domaine.includes(".") && !/^[\d.]+$/.test(domaine) && location.hostname !== "localhost";
    document.cookie = `${nom}=${valeur}; Path=/; Max-Age=31536000; SameSite=Lax${partage ? `; Domain=${domaine}` : ""}`;
  };

  // Thème clair / sombre : le choix est gardé ; sans choix, on suit le système
  document.querySelectorAll("[data-theme-toggle]").forEach(b => b.addEventListener("click", () => {
    const root = document.documentElement;
    const actuel = root.dataset.theme || (matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark");
    const suivant = actuel === "light" ? "dark" : "light";
    root.dataset.theme = suivant;
    try { localStorage.setItem("theme", suivant); } catch {}
    // partagé avec les sous-domaines (shop., docs., status.)
    retenir("mistly-theme", suivant);
  }));

  // Message sur les cookies : montré jusqu'à ce qu'il soit accepté (retenu un an, pour tous les
  // sous-domaines)
  const cookies = document.getElementById("cookies");
  if (cookies && !/(?:^|; )mistly-cookies=1/.test(document.cookie)) {
    cookies.hidden = false;
    cookies.querySelector("[data-cookies-ok]").addEventListener("click", () => {
      retenir("mistly-cookies", "1");
      cookies.hidden = true;
    });
  }

  // Menus déroulants (langue, menu mobile) : fermeture au clic à côté ou avec Échap
  const menus = [...document.querySelectorAll("details.langdd, details.burger, details.dlfmt")];
  document.addEventListener("click", e => menus.forEach(m => { if (!m.contains(e.target)) m.open = false; }));
  document.addEventListener("keydown", e => { if (e.key === "Escape") menus.forEach(m => { m.open = false; }); });
  // Un lien choisi dans un menu le referme
  menus.forEach(m => m.querySelectorAll("a").forEach(a => a.addEventListener("click", () => { m.open = false; })));
  // Un seul menu ouvert à la fois
  menus.forEach(m => m.addEventListener("toggle", () => { if (m.open) menus.forEach(o => { if (o !== m) o.open = false; }); }));
  // le menu Docs s'ouvre au survol : il referme les autres, pour ne pas se superposer à eux
  document.querySelectorAll(".navdd").forEach(d => d.addEventListener("mouseenter", () => menus.forEach(m => { m.open = false; })));

  // Accordéons (FAQ, patch notes) : la hauteur glisse à l'ouverture et à la fermeture. Dans la
  // FAQ (details name="faq"), ouvrir une question referme celle qui était ouverte.
  const accordeons = [...document.querySelectorAll(".qa details, details.rel")];
  accordeons.forEach(d => {
    const summary = d.querySelector("summary");
    if (!summary || reduce || !d.animate) return;   // sans animation : le navigateur gère name="faq"
    // le groupe est géré ici (sinon le navigateur fermerait les autres d'un coup, sans glisser)
    const groupe = d.getAttribute("name");
    d.removeAttribute("name");
    d.dataset.groupe = groupe || "";
    let anim = null;
    const glisser = (de, a, fin) => {
      anim?.cancel();
      d.style.overflow = "hidden";
      anim = d.animate({ height: [`${de}px`, `${a}px`] }, { duration: 320, easing: "cubic-bezier(.25,.8,.25,1)" });
      anim.onfinish = () => { anim = null; d.style.overflow = ""; fin?.(); };
    };
    d.fermer = () => {
      if (!d.open || d.classList.contains("closing")) return;
      d.classList.add("closing");
      glisser(d.offsetHeight, summary.offsetHeight, () => { d.open = false; d.classList.remove("closing"); });
    };
    summary.addEventListener("click", e => {
      e.preventDefault();
      if (d.open && !d.classList.contains("closing")) { d.fermer(); return; }
      if (groupe) accordeons.forEach(autre => { if (autre !== d && autre.dataset.groupe === groupe) autre.fermer?.(); });
      const depart = d.offsetHeight;
      d.classList.remove("closing");
      d.open = true;
      glisser(depart, d.scrollHeight);
    });
  });

  // Patch notes : les anciens liens vers une version (ex. /patch-notes#v0.3.1) mènent à sa page
  const openFromHash = () => {
    const id = decodeURIComponent(location.hash.slice(1));
    const el = id ? document.getElementById(id) : null;
    if (el?.classList.contains("pn-card")) location.replace(el.href);
    else if (el && el.tagName === "DETAILS") el.open = true;
  };
  openFromHash();
  addEventListener("hashchange", openFromHash);

  // Apparition au défilement
  const items = document.querySelectorAll(".reveal");
  if ("IntersectionObserver" in window && !reduce) {
    const io = new IntersectionObserver(entries => entries.forEach(e => {
      if (e.isIntersecting) { e.target.classList.add("in"); io.unobserve(e.target); }
    }), { threshold: 0.12 });
    items.forEach(el => io.observe(el));
  } else {
    items.forEach(el => el.classList.add("in"));
  }

  // Cliquer sur la page où l'on est déjà (lien de la barre, logo…) : on remonte en haut
  // en douceur au lieu de recharger la page.
  document.addEventListener("click", e => {
    const a = e.target.closest("a[href]");
    if (!a || e.defaultPrevented || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || a.target === "_blank") return;
    const url = new URL(a.href, location.href);
    if (url.origin !== location.origin || url.pathname !== location.pathname || url.search || url.hash) return;
    e.preventDefault();
    if (location.hash) history.replaceState(null, "", location.pathname + location.search);
    scrollTo({ top: 0, behavior: reduce ? "auto" : "smooth" });
  });

  // ---------- Documentation ----------
  // Recherche instantanée : filtre les pages sur leur titre, description et intertitres,
  // puis sur tout leur texte dès que l'index plein texte est chargé (au premier caractère tapé).
  let fullText = null, loading = null;
  const loadIndex = () => loading ??= fetch(`/docs/search.json?lang=${document.documentElement.lang}`)
    .then(r => r.json())
    .then(list => { fullText = new Map(list.map(e => [e.slug, e.text])); })
    .catch(() => { fullText = new Map(); });
  document.querySelectorAll(".docs-search input").forEach(input => {
    const scope = input.closest(".docs-side") || input.closest(".docs-hero")?.parentElement || document;
    const filter = () => {
      // Chaque mot doit commencer un mot du texte (« ram » trouve « RAM », pas « programme »).
      const words = input.value.trim().toLowerCase().split(/\s+/).filter(Boolean)
        .map(w => new RegExp(`(^|[^\\p{L}\\p{N}])${w.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}`, "u"));
      scope.querySelectorAll(".docs-nav, .docs-map").forEach(list => {
        let shown = 0;
        list.querySelectorAll("li[data-search]").forEach(li => {
          const body = fullText?.get(li.dataset.slug) ?? "";
          const ok = words.every(w => w.test(li.dataset.search) || w.test(body));
          li.hidden = !ok;
          if (ok) shown++;
        });
        list.querySelectorAll(".nav-sec, .map-sec").forEach(sec => {
          sec.hidden = !sec.querySelector("li[data-search]:not([hidden])");
        });
        const empty = list.querySelector(".docs-empty");
        if (empty) empty.hidden = shown > 0;
      });
    };
    input.addEventListener("input", () => {
      filter();
      if (!fullText) loadIndex().then(filter);
    });
    input.addEventListener("focus", () => { loadIndex(); }, { once: true });
    // `/docs?q=…` (recherche lancée depuis les résultats de Google) : on filtre tout de suite
    const q = new URLSearchParams(location.search).get("q");
    if (q && input.closest(".docs-hero")) { input.value = q; filter(); loadIndex().then(filter); }
    input.addEventListener("keydown", e => {
      if (e.key === "Enter") {
        const first = scope.querySelector("li[data-search]:not([hidden]) a");
        if (first) location.href = first.href;
      } else if (e.key === "Escape") {
        input.value = ""; filter(); input.blur();
      }
    });
  });
  // « / » place le curseur dans la recherche
  document.addEventListener("keydown", e => {
    if (e.key !== "/" || e.ctrlKey || e.metaKey || /^(INPUT|TEXTAREA|SELECT)$/.test(document.activeElement.tagName)) return;
    const input = [...document.querySelectorAll(".docs-search input")].find(i => i.offsetParent);
    if (input) { e.preventDefault(); input.focus(); }
  });

  // Bouton « copier » sur les blocs de code
  document.querySelectorAll(".md-doc pre").forEach(pre => {
    const btn = document.createElement("button");
    btn.type = "button"; btn.className = "copy"; btn.textContent = "Copy";
    btn.addEventListener("click", () => {
      navigator.clipboard?.writeText(pre.querySelector("code")?.innerText ?? pre.innerText).then(() => {
        btn.textContent = "✓"; btn.classList.add("done");
        setTimeout(() => { btn.textContent = "Copy"; btn.classList.remove("done"); }, 1500);
      });
    });
    pre.appendChild(btn);
  });

  // Sommaire : met en avant la section en cours de lecture
  const tocLinks = [...document.querySelectorAll(".docs-toc a")];
  if (tocLinks.length && "IntersectionObserver" in window) {
    const byId = new Map(tocLinks.map(a => [decodeURIComponent(a.hash.slice(1)), a]));
    const visible = new Set();
    const spy = new IntersectionObserver(entries => {
      entries.forEach(e => e.isIntersecting ? visible.add(e.target.id) : visible.delete(e.target.id));
      const current = [...byId.keys()].find(id => visible.has(id));
      if (current) tocLinks.forEach(a => a.classList.toggle("active", a === byId.get(current)));
    }, { rootMargin: "-80px 0px -60% 0px" });
    byId.forEach((_, id) => { const h = document.getElementById(id); if (h) spy.observe(h); });
  }

  if (reduce) return;

  // Défilement fluide à la molette (inertie douce) et sur les liens d'ancre de la page
  let target = scrollY, current = scrollY, raf = 0;
  const clamp = v => Math.max(0, Math.min(document.documentElement.scrollHeight - innerHeight, v));
  const jump = y => scrollTo({ top: y, behavior: "instant" });
  const frame = () => {
    current += (target - current) * 0.1;
    if (Math.abs(target - current) < 0.5) { current = target; jump(current); raf = 0; return; }
    jump(current);
    raf = requestAnimationFrame(frame);
  };
  const animateTo = y => {
    if (!raf) current = scrollY;
    target = clamp(y);
    if (!raf) raf = requestAnimationFrame(frame);
  };
  const innerScrollable = (el, dy) => {
    for (; el && el !== document.body && el !== document.documentElement; el = el.parentElement) {
      const oy = getComputedStyle(el).overflowY;
      if ((oy === "auto" || oy === "scroll") && el.scrollHeight > el.clientHeight) {
        if (dy > 0 ? el.scrollTop + el.clientHeight < el.scrollHeight - 1 : el.scrollTop > 0) return true;
      }
    }
    return false;
  };

  addEventListener("click", e => {
    const a = e.target.closest("a[href*='#']");
    if (!a || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey) return;
    const url = new URL(a.href, location.href);
    if (url.pathname !== location.pathname || url.search !== location.search || !url.hash) return;
    const id = decodeURIComponent(url.hash.slice(1));
    const el = document.getElementById(id);
    if (!el && id !== "top") return;
    e.preventDefault();
    history.pushState(null, "", url.hash);
    if (el && el.tagName === "DETAILS") el.open = true;
    animateTo(id === "top" || !el ? 0 : el.getBoundingClientRect().top + scrollY - HEADER_OFFSET);
  });

  if (!matchMedia("(pointer: fine)").matches) return;
  addEventListener("wheel", e => {
    if (e.ctrlKey || e.defaultPrevented) return;
    let dy = e.deltaY;
    if (e.deltaMode === 1) dy *= 16; else if (e.deltaMode === 2) dy *= innerHeight;
    if (!dy || Math.abs(e.deltaX) > Math.abs(dy) || innerScrollable(e.target, dy)) return;
    e.preventDefault();
    animateTo((raf ? target : scrollY) + dy);
  }, { passive: false });
  addEventListener("scroll", () => { if (!raf) target = current = scrollY; }, { passive: true });
  ["mousedown", "keydown", "touchstart"].forEach(t =>
    addEventListener(t, () => { cancelAnimationFrame(raf); raf = 0; }, { passive: true }));
})();

// Commandes d'installation (#install) : le bouton copie la commande.
(() => {
  "use strict";
  document.addEventListener("click", async e => {
    const b = e.target.closest(".cli-copier");
    if (!b) return;
    try { await navigator.clipboard.writeText(b.dataset.copy); } catch { return; }
    const titre = b.title;
    b.classList.add("done");
    b.title = b.dataset.copied;
    setTimeout(() => { b.classList.remove("done"); b.title = titre; }, 1400);
  });
})();
