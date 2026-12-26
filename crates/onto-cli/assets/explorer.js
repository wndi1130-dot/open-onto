(function(){
"use strict";
const rawEl = document.getElementById("onto-data");
const DATA = JSON.parse(rawEl ? rawEl.textContent : "{}");

function el(tag, cls, text) {
  const n = document.createElement(tag);
  if (cls) n.className = cls;
  if (text !== undefined && text !== null) n.textContent = String(text);
  return n;
}
function clear(node) { while (node.firstChild) node.removeChild(node.firstChild); }

// ── Exact deterministic JS mirror of Rust onto_core::score::rank_with_weights (H5) ──
function rankWhatIf(model, weightMap) {
  if (!model || !model.options || !model.options.length) return [];
  const EPS = 1e-9;
  const options = model.options;
  const cells = model.cells || {};
  const criteria = (model.criteria || []).map(c => {
    const ov = (weightMap && weightMap[c.id] !== undefined) ? Number(weightMap[c.id]) : c.weight;
    const w = (Number.isFinite(ov) && ov >= 0) ? ov : c.weight;
    return Object.assign({}, c, { weight: w });
  });
  const isScored = c => c.weight > 0 && (c.dir === "higher" || c.dir === "lower");
  const isConstraint = c => c.dir === "at_least" || c.dir === "at_most";
  const violates = (c, v) => {
    if (c.dir === "at_least") return v + EPS < c.limit;
    if (c.dir === "at_most") return v - EPS > c.limit;
    return false;
  };
  const normalize = (dir, v, isRating, mn, mx) => {
    let base;
    if (isRating) {
      base = Math.max(0, Math.min(1, (v - 1.0) / 4.0));
    } else if (Math.abs(mx - mn) < EPS) {
      base = 1.0;
    } else {
      base = (v - mn) / (mx - mn);
    }
    return dir === "lower" ? (1.0 - base) : base;
  };
  const getNum = (oid, cid) => {
    const cell = cells[oid + "|" + cid];
    if (!cell || cell.k !== "num") return null;
    return [cell.lo, cell.hi, !!cell.is_rating];
  };

  // Precompute min/max over non-rating numeric cells (all options).
  const bounds = {};
  for (const c of criteria) {
    if (!isScored(c)) continue;
    let mn = Infinity, mx = -Infinity, any = false;
    for (const o of options) {
      const num = getNum(o.id, c.id);
      if (num && !num[2]) {
        any = true;
        if (num[0] < mn) mn = num[0];
        if (num[1] > mx) mx = num[1];
      }
    }
    if (any) bounds[c.id] = [mn, mx];
  }

  const numericHasUnknown = new Set();
  for (const c of criteria) {
    if (isScored(c) && bounds[c.id] && options.some(o => getNum(o.id, c.id) === null)) {
      numericHasUnknown.add(c.id);
    }
  }

  let activeWeightRaw = 0;
  for (const c of criteria) if (isScored(c)) activeWeightRaw += c.weight;
  const activeWeight = activeWeightRaw > 0 ? activeWeightRaw : 1.0;

  const partials = [];
  for (const o of options) {
    const disq = [];
    const unkSet = new Set();
    let hasUnkCon = false;
    let minS = 0, maxS = 0;

    for (const c of criteria) {
      if (!isConstraint(c)) continue;
      const num = getNum(o.id, c.id);
      if (num) {
        const va = violates(c, num[0]);
        const vb = violates(c, num[1]);
        if (va && vb) disq.push(c.id);
        else if (va || vb) { unkSet.add(c.id); hasUnkCon = true; }
      } else {
        unkSet.add(c.id);
        hasUnkCon = true;
      }
    }
    disq.sort();

    if (disq.length === 0) {
      for (const c of criteria) {
        if (!isScored(c)) continue;
        const num = getNum(o.id, c.id);
        if (num) {
          const b = bounds[c.id] || [num[0], num[1]];
          const na = normalize(c.dir, num[0], num[2], b[0], b[1]);
          const nb = normalize(c.dir, num[1], num[2], b[0], b[1]);
          minS += c.weight * Math.min(na, nb);
          maxS += c.weight * Math.max(na, nb);
        } else {
          unkSet.add(c.id);
          maxS += c.weight;
        }
      }
    }
    minS /= activeWeight;
    maxS /= activeWeight;
    partials.push({
      id: o.id, name: o.name,
      min_score: minS, max_score: maxS,
      disqualified_by: disq,
      unknown_criteria: Array.from(unkSet).sort(),
      has_unk_con: hasUnkCon
    });
  }

  const pairwiseDiff = (aid, bid) => {
    let minD = 0, maxD = 0, anySP = false, anySN = false, allNN = true, allNP = true;
    for (const c of criteria) {
      if (!isScored(c)) continue;
      const ca = getNum(aid, c.id);
      const cb = getNum(bid, c.id);
      const w = c.weight;
      let lo, hi, spos, sneg;
      if (ca && cb && (ca[0] !== ca[1] || cb[0] !== cb[1])) {
        const b = bounds[c.id] || [Math.min(ca[0], cb[0]), Math.max(ca[1], cb[1])];
        const a1 = normalize(c.dir, ca[0], ca[2], b[0], b[1]);
        const a2 = normalize(c.dir, ca[1], ca[2], b[0], b[1]);
        const b1 = normalize(c.dir, cb[0], cb[2], b[0], b[1]);
        const b2 = normalize(c.dir, cb[1], cb[2], b[0], b[1]);
        lo = Math.min(b1, b2) - Math.max(a1, a2);
        hi = Math.max(b1, b2) - Math.min(a1, a2);
        spos = lo > EPS; sneg = hi < -EPS;
      } else if (ca && cb) {
        const b = bounds[c.id] || [Math.min(ca[0], cb[0]), Math.max(ca[0], cb[0])];
        const na = normalize(c.dir, ca[0], ca[2], b[0], b[1]);
        const nb = normalize(c.dir, cb[0], cb[2], b[0], b[1]);
        const d = nb - na;
        if (!ca[2] && !cb[2] && numericHasUnknown.has(c.id)) {
          if (d > EPS) { lo = 0; hi = d; spos = true; sneg = false; }
          else if (d < -EPS) { lo = d; hi = 0; spos = false; sneg = true; }
          else { lo = 0; hi = 0; spos = false; sneg = false; }
        } else {
          lo = d; hi = d; spos = d > EPS; sneg = d < -EPS;
        }
      } else if (ca && ca[2] && !cb) {
        const na = normalize(c.dir, ca[0], true, 1.0, 5.0);
        lo = -na; hi = 1.0 - na; spos = false; sneg = false;
      } else if (!ca && cb && cb[2]) {
        const nb = normalize(c.dir, cb[0], true, 1.0, 5.0);
        lo = nb - 1.0; hi = nb; spos = false; sneg = false;
      } else {
        lo = -1.0; hi = 1.0; spos = false; sneg = false;
      }
      minD += w * lo; maxD += w * hi;
      if (spos) anySP = true;
      if (sneg) anySN = true;
      if (lo < -EPS) allNN = false;
      if (hi > EPS) allNP = false;
    }
    const strictPos = minD > EPS || (minD >= -EPS && allNN && anySP);
    const strictNeg = maxD < -EPS || (maxD <= EPS && allNP && anySN);
    return [minD, maxD, strictPos, strictNeg];
  };

  const qualified = partials.filter(p => p.disqualified_by.length === 0);
  const totalOptions = options.length;
  const out = [];
  for (const p of partials) {
    let best, worst;
    if (p.disqualified_by.length === 0) {
      let strictlyBetter = 0, notProvablyWorse = 0;
      for (const o of qualified) {
        if (o.id === p.id) continue;
        const diff = pairwiseDiff(p.id, o.id);
        if (!o.has_unk_con && diff[2]) strictlyBetter++;
        if (!diff[3]) notProvablyWorse++;
      }
      best = 1 + strictlyBetter;
      worst = Math.max(best, 1 + notProvablyWorse);
      if (p.has_unk_con) worst = totalOptions;
    } else {
      best = qualified.length + 1;
      worst = totalOptions;
    }
    out.push({
      id: p.id, name: p.name,
      min_score: p.min_score, max_score: p.max_score,
      disqualified_by: p.disqualified_by,
      unknown_criteria: p.unknown_criteria,
      best_rank: best, worst_rank: worst
    });
  }
  out.sort((a, b) => {
    const aq = a.disqualified_by.length === 0 ? 1 : 0;
    const bq = b.disqualified_by.length === 0 ? 1 : 0;
    if (bq !== aq) return bq - aq;
    const d = (b.min_score + b.max_score) - (a.min_score + a.max_score);
    if (Math.abs(d) > 1e-12) return d;
    return a.id < b.id ? -1 : (a.id > b.id ? 1 : 0);
  });
  return out;
}
window.__ontoRankWhatIf = rankWhatIf;

// ── Header & KPIs ──
if (DATA.title) document.getElementById("page-title").textContent = DATA.title;
if (DATA.public_redacted) document.getElementById("public-pill").classList.remove("hidden");

const kpiEl = document.getElementById("kpi-strip");
const s = DATA.summary || {};
[
  ["Statements", s.statements || 0],
  ["Measurements", s.measurements || 0],
  ["HyperLinks", s.hyperlinks || 0],
  ["Signed Links", (s.signed_links || 0) + "/" + (s.total_links || 0)],
  ["Caught Traps", (DATA.alerts || []).length],
  ["Crux Cards", (DATA.crux || []).length]
].forEach(([lbl, val]) => {
  const box = el("div", "kpi");
  box.appendChild(el("div", "kpi-val", val));
  box.appendChild(el("div", "kpi-lbl", lbl));
  kpiEl.appendChild(box);
});

const fillEl = document.getElementById("fill-bar-wrap");
if (s.fill_summary) fillEl.appendChild(el("span", "", s.fill_summary));
for (const b of s.badges || []) fillEl.appendChild(el("span", pillClass(b.status), b.name + " · " + b.text));

// ── Drawer ──
const drawerBody = document.getElementById("drawer-body");
document.getElementById("drawer-close").addEventListener("click", () => {
  clear(drawerBody);
  drawerBody.appendChild(el("p", "muted", "Select any alert, ledger row, or graph node to inspect provenance."));
});

function showDrawer(title, metaLines, quotes, obsidianFile) {
  clear(drawerBody);
  drawerBody.appendChild(el("h4", "", title));
  for (const m of metaLines) drawerBody.appendChild(el("div", "drawer-meta", m));
  for (const q of quotes) drawerBody.appendChild(el("div", "quote-box", q));
  if (obsidianFile && DATA.obsidian_vault && !DATA.public_redacted) {
    const a = el("a", "obsidian-link", "Open in Obsidian");
    const href = "obsidian://open?vault=" + encodeURIComponent(DATA.obsidian_vault) + "&file=" + encodeURIComponent(obsidianFile);
    a.setAttribute("href", href);
    drawerBody.appendChild(a);
  }
}

function pillClass(status) {
  const map = {
    verified: "pill pill-verified",
    signal: "pill pill-signal",
    conflict: "pill pill-conflict",
    regime_split: "pill pill-regime_split",
    double_deduction: "pill pill-double_deduction",
    opposing: "pill pill-opposing",
    missing: "pill pill-missing"
  };
  return map[status] || "pill pill-neutral";
}

// ── Tab 1: Alerts & Ledger ──
const alertsList = document.getElementById("alerts-list");
const alerts = DATA.alerts || [];
document.getElementById("alerts-count").textContent = alerts.length + " finding(s)";
if (!alerts.length) {
  alertsList.appendChild(el("p", "muted", "No audit traps detected in this scope."));
} else {
  for (const a of alerts) {
    const item = el("div", "alert-item");
    const head = el("div", "alert-head");
    head.appendChild(el("span", pillClass(a.status), a.kind));
    head.appendChild(el("span", "", a.title));
    item.appendChild(head);
    item.appendChild(el("div", "alert-msg", a.message));
    item.addEventListener("click", () => {
      const qs = (a.quotes && a.quotes.length) ? a.quotes : [a.message];
      showDrawer(a.title, ["Kind: " + a.kind, "Statements: " + (a.statements || []).join(", ")], qs, a.wiki_file);
    });
    alertsList.appendChild(item);
  }
}

const ledgerBody = document.getElementById("ledger-tbody");
const ledgerSearch = document.getElementById("ledger-search");
const ledgerFilter = document.getElementById("ledger-filter");

function renderLedger() {
  clear(ledgerBody);
  const q = (ledgerSearch.value || "").trim().toLowerCase();
  const f = ledgerFilter.value;
  const rows = (DATA.ledger || []).filter(r => {
    if (f !== "all" && r.status !== f) return false;
    if (!q) return true;
    return (r.subject + " " + r.metric + " " + r.value + " " + r.claim + " " + r.source).toLowerCase().includes(q);
  });
  for (const r of rows.slice(0, 500)) {
    const tr = el("tr");
    const td0 = el("td"); td0.appendChild(el("span", pillClass(r.status), r.status)); tr.appendChild(td0);
    tr.appendChild(el("td", "", r.subject + (r.metric ? " · " + r.metric : "")));
    tr.appendChild(el("td", "mono", r.value));
    tr.appendChild(el("td", "mono", (r.period || "-") + " / " + (r.basis || "-")));
    tr.appendChild(el("td", "", r.modality + (r.speaker ? " · " + r.speaker : "")));
    tr.appendChild(el("td", "", r.claim));
    tr.addEventListener("click", () => {
      showDrawer(r.subject + " · " + r.metric, [
        "Status: " + r.status + " | Statement: " + r.statement_id,
        "Source: " + r.source,
        "Normalized: " + r.value
      ], [r.quote || r.claim], r.wiki_file);
    });
    ledgerBody.appendChild(tr);
  }
  if (!rows.length) {
    const tr = el("tr");
    const td = el("td", "muted", "No ledger rows match current filter.");
    td.setAttribute("colspan", "6");
    tr.appendChild(td);
    ledgerBody.appendChild(tr);
  }
}
ledgerSearch.addEventListener("input", renderLedger);
ledgerFilter.addEventListener("change", renderLedger);
renderLedger();

// ── Tab 2: 2.5D Strata Canvas & PAOHVis Matrix ──
const canvas = document.getElementById("strata-canvas");
const ctx = canvas.getContext("2d");
const layerFilter = document.getElementById("strata-layer-filter");
const regimeFilter = document.getElementById("strata-regime-filter");
const graph = DATA.graph || { nodes: [], edges: [], hyperlinks: [], folded: 0 };

if (graph.folded > 0) {
  const b = document.getElementById("fold-banner");
  b.textContent = "Showing top " + graph.nodes.length + " nodes by degree/recency (" + graph.folded + " additional nodes folded for instant render).";
  b.classList.remove("hidden");
}

let panX = 0, panY = 0, zoom = 1, dragging = false, lastX = 0, lastY = 0;

function drawStrata() {
  const w = canvas.width, h = canvas.height;
  ctx.clearRect(0, 0, w, h);
  ctx.save();
  ctx.translate(panX, panY);
  ctx.scale(zoom, zoom);

  const lf = layerFilter.value;
  const rf = (regimeFilter.value || "").trim().toLowerCase();
  const layers = ["macro", "meso", "micro", "unanchored"];
  const layerColors = { macro: "#eef4fb", meso: "#f6f4f0", micro: "#eef7f3", unanchored: "#f3f4f6" };

  // Draw orthographic 2.5D strata planes
  layers.forEach((ly, idx) => {
    const y0 = 26 + idx * 120;
    ctx.fillStyle = layerColors[ly];
    ctx.strokeStyle = "#d1cdc4";
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(45, y0);
    ctx.lineTo(w - 25, y0);
    ctx.lineTo(w - 45, y0 + 96);
    ctx.lineTo(25, y0 + 96);
    ctx.closePath();
    ctx.fill();
    ctx.stroke();
    ctx.fillStyle = "#0b2a4a";
    ctx.font = "700 11px system-ui,sans-serif";
    ctx.fillText(ly.toUpperCase(), 38, y0 + 16);
  });

  const nodeMap = {};
  const visNodes = graph.nodes.filter(n => {
    if (lf !== "all" && n.layer !== lf) return false;
    if (rf && !(n.name.toLowerCase().includes(rf) || (n.kind || "").toLowerCase().includes(rf))) return false;
    return true;
  });
  for (const n of visNodes) nodeMap[n.id] = n;

  // Draw edges
  for (const e of graph.edges) {
    const a = nodeMap[e.src], b = nodeMap[e.dst];
    if (!a || !b) continue;
    if (rf && !(e.label || "").toLowerCase().includes(rf) && !(e.kind || "").toLowerCase().includes(rf)) continue;
    ctx.save();
    ctx.beginPath();
    if (e.kind === "inhibits") { ctx.strokeStyle = "#d55e00"; ctx.setLineDash([6, 4]); }
    else if (e.kind === "regime_boundary") { ctx.strokeStyle = "#009e73"; ctx.setLineDash([2, 4]); }
    else if (e.kind === "opposing") { ctx.strokeStyle = "#cc79a7"; ctx.lineWidth = 2.2; }
    else if (e.kind === "promotes") { ctx.strokeStyle = "#0072b2"; }
    else { ctx.strokeStyle = "#6b7280"; }
    const mx = (a.x + b.x) * 0.5, my = (a.y + b.y) * 0.5 - 16;
    ctx.moveTo(a.x, a.y);
    ctx.quadraticCurveTo(mx, my, b.x, b.y);
    ctx.stroke();
    ctx.restore();
  }

  // Draw nodes
  for (const n of visNodes) {
    ctx.beginPath();
    ctx.arc(n.x, n.y, n.hyper ? 7 : 5.5, 0, Math.PI * 2);
    ctx.fillStyle = n.hyper ? "#0b2a4a" : "#ffffff";
    ctx.fill();
    ctx.lineWidth = 2;
    ctx.strokeStyle = "#0b2a4a";
    ctx.stroke();
    ctx.fillStyle = "#141a21";
    ctx.font = "11px system-ui,sans-serif";
    ctx.fillText(n.name.slice(0, 26), n.x + 8, n.y + 4);
  }
  ctx.restore();
}

canvas.addEventListener("mousedown", ev => { dragging = true; lastX = ev.clientX; lastY = ev.clientY; });
window.addEventListener("mouseup", () => { dragging = false; });
canvas.addEventListener("mousemove", ev => {
  if (!dragging) return;
  panX += ev.clientX - lastX; panY += ev.clientY - lastY;
  lastX = ev.clientX; lastY = ev.clientY;
  drawStrata();
});
canvas.addEventListener("wheel", ev => {
  ev.preventDefault();
  zoom = Math.max(0.4, Math.min(3.0, zoom * (ev.deltaY < 0 ? 1.1 : 0.9)));
  drawStrata();
}, { passive: false });
canvas.addEventListener("click", ev => {
  const rect = canvas.getBoundingClientRect();
  const cx = ((ev.clientX - rect.left) * (canvas.width / rect.width) - panX) / zoom;
  const cy = ((ev.clientY - rect.top) * (canvas.height / rect.height) - panY) / zoom;
  let best = null, bestD = 18;
  for (const n of graph.nodes) {
    const d = Math.hypot(n.x - cx, n.y - cy);
    if (d < bestD) { best = n; bestD = d; }
  }
  if (best) {
    const inc = graph.edges.filter(e => e.src === best.id || e.dst === best.id)
      .map(e => e.src_name + " --[" + e.label + " (" + e.kind + ")]--> " + e.dst_name);
    showDrawer(best.name, ["Layer: " + best.layer + " | Kind: " + best.kind, "Degree: " + best.degree], inc.length ? inc : ["No incident edges in current view."], null);
  }
});
layerFilter.addEventListener("change", drawStrata);
regimeFilter.addEventListener("input", drawStrata);
drawStrata();

// PAOHVis Hypergraph Matrix
function renderPaoh() {
  const wrap = document.getElementById("paoh-container");
  clear(wrap);
  const hs = graph.hyperlinks || [];
  if (!hs.length) {
    wrap.appendChild(el("p", "muted", "No multi-input HyperLinks recorded in this scope yet."));
    return;
  }
  const entSet = [];
  const seen = new Set();
  for (const h of hs) {
    for (const m of h.members) {
      if (!seen.has(m.entity)) { seen.add(m.entity); entSet.push(m.entity); }
    }
  }
  const tbl = el("table", "paoh-table");
  const thead = el("thead");
  const hr = el("tr");
  hr.appendChild(el("th", "", "Entity \\ HyperLink"));
  for (const h of hs) hr.appendChild(el("th", "", h.id + " (" + h.combinator + ")"));
  thead.appendChild(hr);
  tbl.appendChild(thead);
  const tbody = el("tbody");
  const sym = { cause: "●", agent: "●", condition: "◆", inhibitor: "✕", effect: "▲", member: "○" };
  for (const ent of entSet) {
    const tr = el("tr");
    tr.appendChild(el("td", "", ent));
    for (const h of hs) {
      const m = h.members.find(x => x.entity === ent);
      tr.appendChild(el("td", "", m ? (sym[m.role] || "•") + " " + m.role : ""));
    }
    tbody.appendChild(tr);
  }
  tbl.appendChild(tbody);
  wrap.appendChild(tbl);
}
renderPaoh();

document.getElementById("btn-mode-strata").addEventListener("click", () => {
  document.getElementById("btn-mode-strata").classList.add("active");
  document.getElementById("btn-mode-paoh").classList.remove("active");
  document.getElementById("strata-view").classList.remove("hidden");
  document.getElementById("paoh-view").classList.add("hidden");
  drawStrata();
});
document.getElementById("btn-mode-paoh").addEventListener("click", () => {
  document.getElementById("btn-mode-paoh").classList.add("active");
  document.getElementById("btn-mode-strata").classList.remove("active");
  document.getElementById("paoh-view").classList.remove("hidden");
  document.getElementById("strata-view").classList.add("hidden");
});

// ── Tab 3: Crux & What-If ──
const cruxGrid = document.getElementById("crux-grid");
const cruxes = DATA.crux || [];
document.getElementById("crux-count").textContent = cruxes.length + " card(s)";
if (!cruxes.length) {
  cruxGrid.appendChild(el("p", "muted", "No crux cards detected in this scope."));
} else {
  for (const c of cruxes) {
    const card = el("div", "crux-card");
    card.appendChild(el("div", "crux-title", c.title));
    const cols = el("div", "crux-cols");
    const ba = el("div", "crux-box"); ba.appendChild(el("strong", "", "Reading A: ")); ba.appendChild(document.createTextNode(c.reading_a));
    const bb = el("div", "crux-box"); bb.appendChild(el("strong", "", "Reading B: ")); bb.appendChild(document.createTextNode(c.reading_b));
    cols.appendChild(ba); cols.appendChild(bb);
    card.appendChild(cols);
    card.appendChild(el("div", "crux-check", "Discriminating check: " + c.check));
    cruxGrid.appendChild(card);
  }
}

const wiCtrl = document.getElementById("whatif-controls");
const wiRes = document.getElementById("whatif-results");
const wiModel = DATA.whatif;
const currentWeights = {};

function renderWhatIf() {
  clear(wiRes);
  if (!wiModel || !wiModel.options || !wiModel.options.length) {
    wiRes.appendChild(el("p", "muted", "No decision options/criteria in this scope."));
    return;
  }
  const ranks = rankWhatIf(wiModel, currentWeights);
  for (const r of ranks) {
    const row = el("div", "rank-row");
    const head = el("div", "rank-head");
    const badge = (r.best_rank === 1 && r.worst_rank > 1) ? " [CONTESTED]" : (r.disqualified_by.length ? " [INFEASIBLE]" : "");
    head.appendChild(el("span", "", "#" + r.best_rank + ".." + r.worst_rank + " " + r.name + badge));
    head.appendChild(el("span", "mono", r.min_score.toFixed(3) + " .. " + r.max_score.toFixed(3)));
    row.appendChild(head);
    const bg = el("div", "rank-bar-bg");
    const fill = el("div", "rank-bar-fill");
    const leftPct = Math.max(0, Math.min(100, r.min_score * 100));
    const widthPct = Math.max(2, Math.min(100 - leftPct, (r.max_score - r.min_score) * 100));
    fill.style.left = leftPct.toFixed(1) + "%";
    fill.style.width = widthPct.toFixed(1) + "%";
    bg.appendChild(fill);
    row.appendChild(bg);
    wiRes.appendChild(row);
  }
}

if (wiModel && wiModel.criteria && wiModel.criteria.length) {
  for (const c of wiModel.criteria) {
    if (c.dir !== "higher" && c.dir !== "lower") continue;
    currentWeights[c.id] = c.weight;
    const box = el("div", "slider-box");
    const lbl = el("label");
    lbl.appendChild(el("span", "", c.name));
    const valSpan = el("span", "mono", c.weight.toFixed(2));
    lbl.appendChild(valSpan);
    box.appendChild(lbl);
    const inp = el("input");
    inp.setAttribute("type", "range");
    inp.setAttribute("min", "0");
    inp.setAttribute("max", "5");
    inp.setAttribute("step", "0.1");
    inp.value = String(c.weight);
    inp.addEventListener("input", () => {
      const v = parseFloat(inp.value);
      currentWeights[c.id] = v;
      valSpan.textContent = v.toFixed(2);
      renderWhatIf();
    });
    box.appendChild(inp);
    wiCtrl.appendChild(box);
  }
}
renderWhatIf();

const spList = document.getElementById("signpost-list");
const sps = DATA.signposts || [];
if (!sps.length) {
  spList.appendChild(el("p", "muted", "No test/signpost items recorded in this scope."));
} else {
  for (const sp of sps) {
    const it = el("div", "alert-item");
    const head = el("div", "alert-head");
    head.appendChild(el("span", "pill pill-verified", "Sep " + sp.separated_hypotheses));
    if (sp.eig_nats !== null && sp.eig_nats !== undefined) {
      head.appendChild(el("span", "pill pill-regime_split", "EIG " + sp.eig_nats.toFixed(3) + " nats"));
    }
    head.appendChild(el("span", "", sp.test_text));
    it.appendChild(head);
    it.appendChild(el("div", "alert-msg", sp.note));
    spList.appendChild(it);
  }
}

// ── Tab switching ──
document.querySelectorAll(".tab").forEach(btn => {
  btn.addEventListener("click", () => {
    document.querySelectorAll(".tab").forEach(b => { b.classList.remove("active"); b.setAttribute("aria-selected", "false"); });
    document.querySelectorAll(".panel").forEach(p => p.classList.remove("active"));
    btn.classList.add("active");
    btn.setAttribute("aria-selected", "true");
    const tgt = document.getElementById("panel-" + btn.getAttribute("data-tab"));
    if (tgt) tgt.classList.add("active");
    if (btn.getAttribute("data-tab") === "strata") drawStrata();
  });
});
})();
