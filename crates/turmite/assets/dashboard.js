// Optional: copy buttons and confirm prompts. Every page works without this file.

// Browsers give the clipboard API to HTTPS pages only. A dashboard on a local network can use plain HTTP.
const copyText = async (text) => {
  if (navigator.clipboard) return navigator.clipboard.writeText(text);
  const field = document.createElement("textarea");
  field.value = text;
  field.readOnly = true;
  field.className = "sr";
  document.body.append(field);
  field.select();
  const copied = document.execCommand("copy");
  field.remove();
  if (!copied) throw new Error("The browser refused to copy.");
};

document.addEventListener("click", (e) => {
  const copy = e.target.closest("[data-copy]");
  if (copy) {
    e.preventDefault();
    copyText(copy.getAttribute("data-copy")).then(() => {
      const label = copy.textContent;
      copy.textContent = "Copied";
      copy.classList.add("copied");
      setTimeout(() => { copy.textContent = label; copy.classList.remove("copied"); }, 1400);
    });
  }
});
document.addEventListener("submit", (e) => {
  const msg = e.target.getAttribute("data-confirm");
  if (msg && !window.confirm(msg)) e.preventDefault();
});
document.querySelectorAll("[data-copy]").forEach((el) => { el.hidden = false; });

// The theme form: the preview follows each change. Without this script the Preview button does it.
const form = document.getElementById("theme");
if (form) {
  const frame = document.querySelector("iframe[name=preview]");
  const problem = document.getElementById("theme-problem");
  const query = () => new URLSearchParams(new FormData(form)).toString();
  const theme = { css: "", attrs: [] };
  let turn = 0;

  const paint = (doc) => {
    if (!doc || !doc.head) return;
    for (const [name, value] of theme.attrs) doc.documentElement.setAttribute(name, value);
    for (const link of doc.querySelectorAll('link[href*="theme.css"]')) link.disabled = true;
    if (!doc.adoptedStyleSheets.length) doc.adoptedStyleSheets = [new doc.defaultView.CSSStyleSheet()];
    doc.adoptedStyleSheets[0].replaceSync(theme.css);
  };
  const update = async () => {
    if (!form.checkValidity()) return;
    const mine = ++turn;
    const r = await fetch(`${form.dataset.preview}/theme.css?${query()}`);
    if (!r.ok || mine !== turn) return;
    theme.css = await r.text();
    const data = new FormData(form);
    theme.attrs = [...form.querySelectorAll("[data-attr]")].map((g) => [g.dataset.attr, data.get(g.querySelector("input").name)]);
    if (data.get("mode") === "auto") theme.attrs.push(["data-theme", data.get("show")]);
    problem.textContent = r.headers.get("x-theme-problem") || "";
    problem.hidden = !problem.textContent;
    const doc = frame.contentDocument;
    paint(doc);
    paint(doc?.querySelector("iframe")?.contentDocument);
  };

  const pickers = form.querySelectorAll("input[data-for]");
  for (const p of pickers) {
    p.hidden = false;
    p.addEventListener("input", () => { form.elements[p.dataset.for].value = p.value; });
    form.elements[p.dataset.for].addEventListener("input", (e) => {
      const hex = e.target.value.trim().replace(/^#?/, "#");
      if (/^#([0-9a-f]{3}){1,2}$/i.test(hex)) p.value = hex.length === 4 ? hex.replace(/[0-9a-f]/gi, "$&$&") : hex;
    });
  }
  form.elements.radius.addEventListener("input", (e) => { form.querySelector("output").value = `${e.target.value} px`; });
  document.addEventListener("input", (e) => {
    if (e.target.form !== form) return;
    if (e.target.name === "state") frame.contentWindow.location.replace(`${form.dataset.preview}?${query()}`);
    else update();
  });
  form.querySelector("[data-no-script]").hidden = true;
}
