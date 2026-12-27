/*  Mistly Web · https://mistly.cc · Misty License 1.0
 *  Formulaire « Report bug » : aperçu des images choisies, glisser-déposer, 4 images de 5 Mo au plus.
 *  Sans JavaScript, le formulaire marche tel quel (le serveur vérifie tout). */
(() => {
  const form = document.querySelector("[data-bug-form]");
  if (!form) return;
  const input = form.querySelector("[data-bug-images]");
  const zone = input.closest(".bg-drop");
  const apercus = form.querySelector("[data-bug-previews]");
  const MAX = 4, TAILLE = 5 * 1024 * 1024, TYPES = ["image/png", "image/jpeg", "image/webp"];
  const fr = document.documentElement.lang === "fr";
  let fichiers = [];

  const majInput = () => {
    const dt = new DataTransfer();
    fichiers.forEach(f => dt.items.add(f));
    input.files = dt.files;
  };
  const dessiner = () => {
    apercus.replaceChildren();
    fichiers.forEach((f, i) => {
      const fig = document.createElement("figure");
      const img = document.createElement("img");
      img.alt = "";
      img.src = URL.createObjectURL(f);
      img.onload = () => URL.revokeObjectURL(img.src);
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = "✕";
      b.setAttribute("aria-label", fr ? "Retirer l'image" : "Remove the image");
      b.onclick = () => { fichiers.splice(i, 1); majInput(); dessiner(); };
      const c = document.createElement("figcaption");
      c.textContent = (f.size / 1024 / 1024).toFixed(1) + " Mo".replace("Mo", fr ? "Mo" : "MB");
      fig.append(img, b, c);
      apercus.append(fig);
    });
  };
  const ajouter = liste => {
    let refus = "";
    for (const f of liste) {
      if (fichiers.length >= MAX) { refus = fr ? "4 images au plus." : "4 images at most."; break; }
      if (!TYPES.includes(f.type)) { refus = fr ? "Seules les images PNG, JPEG et WebP sont acceptées." : "Only PNG, JPEG and WebP images are accepted."; continue; }
      if (f.size > TAILLE) { refus = fr ? "Une image dépasse 5 Mo." : "An image is over 5 MB."; continue; }
      fichiers.push(f);
    }
    majInput();
    dessiner();
    if (refus) alert(refus);
  };
  input.addEventListener("change", () => { const l = [...input.files]; fichiers = []; ajouter(l); });
  ["dragenter", "dragover"].forEach(e => zone.addEventListener(e, ev => { ev.preventDefault(); zone.classList.add("over"); }));
  ["dragleave", "drop"].forEach(e => zone.addEventListener(e, ev => { ev.preventDefault(); zone.classList.remove("over"); }));
  zone.addEventListener("drop", ev => ajouter([...ev.dataTransfer.files]));
  // coller une capture (Ctrl+V)
  document.addEventListener("paste", ev => {
    const imgs = [...(ev.clipboardData?.files || [])].filter(f => TYPES.includes(f.type));
    if (imgs.length) ajouter(imgs);
  });
  // Captcha (Turnstile) : son script, une fois le thème de la page connu
  const captcha = form.querySelector("[data-bug-captcha]");
  const attente = form.querySelector("[data-bug-attente]");
  if (captcha) {
    captcha.dataset.theme = document.documentElement.dataset.theme || "auto";
    const s = document.createElement("script");
    s.src = captcha.dataset.bugCaptcha + "/turnstile/v0/api.js";
    s.async = true;
    document.head.append(s);
  }
  form.addEventListener("submit", ev => {
    // sans la réponse du captcha, le serveur refuserait et le texte serait perdu : on reste ici
    const attend = !!captcha && !form.querySelector("[name=cf-turnstile-response]")?.value;
    attente.hidden = !attend;
    if (attend) { ev.preventDefault(); return; }
    const b = form.querySelector("button[type=submit]:not([form])");
    if (b) { b.disabled = true; b.querySelector("span").textContent = fr ? "Envoi…" : "Sending…"; }
  });
})();
