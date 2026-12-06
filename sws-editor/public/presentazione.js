// The presentation page of the cloud (07-12-2026). A separate file because the
// server allows scripts only from its own origin (`script-src 'self'`).
//
// 1. An old link to the root with `#pair=…` (the QR code of a panel) goes on
//    to the IDE, which reads it.
// 2. The texts are English in the HTML. The Italian ones are in `data-it`.
//    The language is the saved one, or the one of the browser.
// 3. Whoever has a session already sees «Open your projects» instead of «Log in».
(function () {
  "use strict";

  if (location.hash.indexOf("#pair=") === 0) {
    location.replace("/accedi" + location.hash);
    return;
  }

  var CHIAVE = "sws.presentazione.lingua";
  var lingua = "en";
  try {
    var salvata = localStorage.getItem(CHIAVE);
    lingua = salvata === "it" || salvata === "en"
      ? salvata
      : ((navigator.language || "en").toLowerCase().indexOf("it") === 0 ? "it" : "en");
  } catch (e) { /* private window: the browser language is enough */ }

  var nodi = Array.prototype.slice.call(document.querySelectorAll("[data-it]"));
  nodi.forEach(function (n) { n.setAttribute("data-en", n.textContent); });

  var haSessione = false;
  try { haSessione = !!localStorage.getItem("sws.auth"); } catch (e) { /* none */ }

  function applica() {
    document.documentElement.lang = lingua;
    nodi.forEach(function (n) { n.textContent = n.getAttribute(lingua === "it" ? "data-it" : "data-en"); });
    if (haSessione) {
      ["accedi", "accedi2", "accedi3"].forEach(function (id) {
        var el = document.getElementById(id);
        if (el) el.textContent = lingua === "it" ? "Apri i tuoi progetti" : "Open your projects";
      });
    }
    var l = document.getElementById("lingua");
    if (l) l.textContent = lingua === "it" ? "EN" : "IT";
  }

  document.getElementById("lingua").addEventListener("click", function () {
    lingua = lingua === "it" ? "en" : "it";
    try { localStorage.setItem(CHIAVE, lingua); } catch (e) { /* nothing to save */ }
    applica();
  });

  var ind = document.getElementById("indirizzo");
  if (ind) ind.textContent = location.origin + "/accedi";

  applica();
})();
