// Captura cada tela do app com IPC simulado e mede problemas de layout.
// Uso: node scripts/layout/shots.mjs [porta]   (sem porta, sobe o vite dev)
import { chromium } from "playwright-core";
import { spawn } from "node:child_process";
import { readFileSync, mkdirSync, writeFileSync, existsSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const appDir = resolve(here, "../..");
const OUT = process.env.SHOTS_OUT || "/tmp/layout-shots";
const deviceLayout = readFileSync(resolve(here, "../../../crates/salamandra-driver-k500/layouts/k500-b94.json"), "utf8");
const mouseLayout = readFileSync(resolve(here, "../../../crates/salamandra-driver-redragon/layouts/m901-1.json"), "utf8");
const mock = readFileSync(resolve(here, "mock-ipc.js"), "utf8");
const themes = ["light", "dark"];
const sizes = [[900, 600], [1400, 900]];
const CHROME = ["/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/usr/bin/google-chrome", "/usr/bin/chromium"].find(existsSync);

// nome, tela da barra lateral, aba interna, vazio?
const screens = [
  ["perfil-geral", "Perfis", "Geral"], ["perfil-dpi", "Perfis", "DPI"], ["perfil-luz", "Perfis", "Luz"], ["perfil-botoes", "Perfis", "Botões"],
  ["macros", "Macros"], ["macros-teclado", "Macros#2"], ["acoes", "Ações"], ["luz-teclado", "Luz"], ["teclas", "Teclas"], ["luz-por-tecla", "Luz por tecla"],
  ["atalhos-globais", "Atalhos globais"], ["sobre", "Sobre"], ["vazio", null, null, true],
];

let server;
let port = process.argv[2];
if (!port) {
  port = "5199";
  server = spawn("npx", ["vite", "dev", "--port", port, "--strictPort"], { cwd: appDir, stdio: "ignore" });
}
const url = `http://localhost:${port}/`;
for (let i = 0; i < 100; i++) {
  if (await fetch(url).then((r) => r.ok).catch(() => false)) break;
  await new Promise((r) => setTimeout(r, 300));
  if (i === 99) { server?.kill(); throw new Error("vite não respondeu"); }
}

// Roda dentro da página: acha problemas de layout.
const measure = () => {
  const vw = innerWidth, vh = innerHeight;
  const desc = (e) => {
    const cls = typeof e.className === "string" ? e.className.trim().split(/\s+/).filter(Boolean).slice(0, 2).join(".") : "";
    return e.tagName.toLowerCase() + (cls ? "." + cls : "") + ((e.textContent || "").trim().slice(0, 30) ? ` "${(e.textContent || "").trim().slice(0, 30).replace(/\s+/g, " ")}"` : "");
  };
  const visible = (e) => { const r = e.getBoundingClientRect(); const s = getComputedStyle(e); return r.width > 0 && r.height > 0 && s.visibility !== "hidden" && s.display !== "none"; };
  const hOverflow = [], outside = [];
  const all = [...document.querySelectorAll("body *")].filter(visible);
  for (const e of all) {
    if (!(e.tagName === "INPUT" && getComputedStyle(e).textOverflow === "ellipsis") && e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).overflowX !== "auto" && getComputedStyle(e).overflowX !== "scroll")
      hOverflow.push({ el: desc(e), scrollWidth: e.scrollWidth, clientWidth: e.clientWidth });
    const r = e.getBoundingClientRect();
    if (r.right > vw + 1 || r.left < -1 || (r.bottom > vh + 1 && !e.closest("main, .content, .body, [style*=overflow]") && getComputedStyle(e).position === "fixed"))
      if (!all.some((p) => p !== e && p.contains(e) && ["auto", "scroll"].includes(getComputedStyle(p).overflowX)))
        outside.push({ el: desc(e), rect: [r.left, r.top, r.right, r.bottom].map(Math.round) });
  }
  if (document.documentElement.scrollWidth > vw) hOverflow.push({ el: "documento", scrollWidth: document.documentElement.scrollWidth, clientWidth: vw });
  // Rodapé .bar cobrindo o fim de uma área rolável.
  const covered = [];
  for (const bar of document.querySelectorAll(".bar")) {
    if (!visible(bar)) continue;
    const b = bar.getBoundingClientRect();
    for (const e of all) {
      if (bar.contains(e) || e.contains(bar)) continue;
      const r = e.getBoundingClientRect();
      const ov = Math.min(r.bottom, b.bottom) - Math.max(r.top, b.top);
      const ovx = Math.min(r.right, b.right) - Math.max(r.left, b.left);
      // Recortado por um contêiner rolável que termina acima da barra: não está coberto.
      let clipped = false;
      for (let p = e.parentElement; p && p !== document.body; p = p.parentElement)
        if (!p.contains(bar) && ["auto", "scroll", "hidden"].includes(getComputedStyle(p).overflowY) && p.getBoundingClientRect().bottom <= b.top + 1) clipped = true;
      if (!clipped && ov > 1 && ovx > 1 && e.children.length === 0 && (e.textContent || e.tagName === "INPUT" || e.tagName === "SELECT" || e.tagName === "BUTTON"))
        covered.push({ el: desc(e), overlapPx: Math.round(ov) });
    }
    // Último elemento rolável alcançável: o conteúdo rolado ao fim ainda fica sob a barra?
    for (const e of document.querySelectorAll("*")) {
      const s = getComputedStyle(e);
      if (!["auto", "scroll"].includes(s.overflowY) || e.scrollHeight <= e.clientHeight + 1 || bar.contains(e)) continue;
      const prev = e.scrollTop; e.scrollTop = e.scrollHeight;
      const sr = e.getBoundingClientRect();
      const kids = [...e.querySelectorAll("*")].filter(visible);
      const last = kids.reduce((m, k) => (k.getBoundingClientRect().bottom > (m?.getBoundingClientRect().bottom ?? -1) ? k : m), null);
      if (last && last.getBoundingClientRect().bottom > b.top + 1 && sr.bottom > b.top + 1)
        covered.push({ el: "fim da rolagem de " + desc(e) + " -> " + desc(last), overlapPx: Math.round(last.getBoundingClientRect().bottom - b.top) });
      e.scrollTop = prev;
    }
  }
  return { hOverflow, outside, covered };
};

mkdirSync(OUT, { recursive: true });
if (!CHROME) {
  console.error("Chrome não encontrado (Google Chrome, google-chrome ou chromium). Instale um deles.");
  process.exit(2);
}
const browser = await chromium.launch({ executablePath: CHROME, headless: true });
const report = [];
let count = 0;
try {
  for (const theme of themes) for (const [w, h] of sizes) for (const [name, nav, tab, empty] of screens) {
    const ctx = await browser.newContext({ viewport: { width: w, height: h }, colorScheme: theme, locale: "pt-BR" });
    const page = await ctx.newPage();
    const errors = [];
    page.on("pageerror", (e) => errors.push(String(e)));
    await page.addInitScript(`window.__MOCK = ${JSON.stringify({ empty: !!empty })};`);
    await page.addInitScript(`window.__LAYOUT = ${deviceLayout}; window.__MOUSE_LAYOUT = ${mouseLayout};`);
    await page.addInitScript(mock);
    await page.goto(url, { waitUntil: "networkidle" });
    await page.waitForTimeout(400);
    if (nav) {
      const [label, nth] = nav.split("#");
      await page.locator("nav.sidebar button.item", { hasText: new RegExp(`^\\s*${label}\\s*$`) }).nth(nth ? Number(nth) - 1 : 0).click();
      await page.waitForTimeout(250);
    }
    if (tab) {
      await page.locator(".tabs button", { hasText: new RegExp(`^\\s*${tab}\\s*$`) }).first().click();
      await page.waitForTimeout(250);
    }
    const file = `${OUT}/${name}-${theme}-${w}x${h}.png`;
    await page.screenshot({ path: file });
    count++;
    const m = await page.evaluate(measure);
    report.push({ screen: name, theme, size: `${w}x${h}`, file, errors, ...m });
    await ctx.close();
  }
} finally {
  await browser.close();
  server?.kill();
}
writeFileSync(`${OUT}/report.json`, JSON.stringify(report, null, 2));
console.log(`${count} capturas em ${OUT}`);
let issues = 0;
for (const r of report) {
  const n = r.hOverflow.length + r.outside.length + r.covered.length + r.errors.length;
  if (!n) continue;
  issues += n;
  console.log(`\n${r.screen} ${r.theme} ${r.size}`);
  for (const x of r.hOverflow) console.log(`  overflow-x: ${x.el} (${x.scrollWidth}>${x.clientWidth})`);
  for (const x of r.outside) console.log(`  fora da janela: ${x.el} [${x.rect}]`);
  for (const x of r.covered) console.log(`  coberto pelo rodapé: ${x.el} (${x.overlapPx}px)`);
  for (const x of r.errors) console.log(`  erro de página: ${x}`);
}
console.log(`\nTotal de achados: ${issues} (detalhes em ${OUT}/report.json)`);
process.exit(issues > 0 ? 1 : 0);
