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
// La gare de la page « Bientôt » (views/bientot.rs) : la vidéo démarre seule, sauf si le visiteur
// demande moins d'animations ou économise ses données ; un bouton la met en pause, et elle s'arrête hors de l'écran.
(() => {
  "use strict";
  const video = document.getElementById("gare"), bouton = document.getElementById("gare-pause");
  if (!video || !bouton) return;
  let voulue = !matchMedia("(prefers-reduced-motion: reduce)").matches && !navigator.connection?.saveData;
  let visible = true;
  const appliquer = () => {
    bouton.classList.toggle("arretee", !voulue);
    bouton.setAttribute("aria-label", voulue ? bouton.dataset.pause : bouton.dataset.play);
    if (voulue && visible) video.play().catch(() => { voulue = false; bouton.classList.add("arretee"); bouton.setAttribute("aria-label", bouton.dataset.play); });
    else video.pause();
  };
  bouton.hidden = false;
  bouton.addEventListener("click", () => { voulue = !voulue; appliquer(); });
  if ("IntersectionObserver" in window) new IntersectionObserver(([e]) => { visible = e.isIntersecting; appliquer(); }).observe(video);
  else appliquer();
})();
