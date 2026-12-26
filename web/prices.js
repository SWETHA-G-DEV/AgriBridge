const PRICES_API = "";
const ADMIN_ID = "a0000000-0000-4000-8000-000000000003";

function adminHeaders() {
  return agriHeaders("admin");
}

async function loadMarketPrices() {
  const tbody = document.getElementById("marketRows");
  if (!tbody) return;
  try {
    const r = await fetch(PRICES_API + "/api/prices?status=approved");
    const data = await r.json();
    showOfflineNote(r.headers);
    if (!r.ok || !data.prices || !data.prices.length) return;

    const seen = new Set();
    const rows = data.prices.filter((p) => { const k = p.commodity_name_en + p.market_name_en + p.grade; return !seen.has(k) && seen.add(k); }).sort((a, b) =>
      a.commodity_name_en.localeCompare(b.commodity_name_en) ||
      a.market_name_en.localeCompare(b.market_name_en)
    );

    showTrend(data.prices);
    tbody.innerHTML = "";
    rows.forEach((p) => {
      const tr = document.createElement("tr");
      const district = p.market_name_en.replace(/ Market$/i, "");
      [
        p.market_name_en,
        district,
        p.commodity_name_en,
        "\u20B9" + Number(p.modal_price).toFixed(2)
      ].forEach((v) => {
        const td = document.createElement("td");
        td.textContent = v;
        tr.appendChild(td);
      });
      if (Date.now() - Date.parse(p.price_date) >= 8 * 86400000) tr.dataset.old = p.price_date;
      tbody.appendChild(tr);
    });

    const cf = document.getElementById("compareForm");
    await loadMarketFees(rows);
    if (cf) cf.requestSubmit();
  } catch (err) {
    console.log("Could not load prices from backend", err);
  }
}

function ensurePendingPanel() {
  let panel = document.getElementById("pendingPrices");
  if (panel) return panel;
  panel = document.createElement("div");
  panel.id = "pendingPrices";
  panel.style.cssText = "margin-top:24px;padding:16px;border:1px solid #cfd8c4;border-radius:12px;background:#fff;";
  const head = document.createElement("div");
  head.style.cssText = "display:flex;justify-content:space-between;align-items:center;";
  const h = document.createElement("h3");
  h.textContent = "Pending price approvals";
  const refresh = document.createElement("button");
  refresh.type = "button";
  refresh.textContent = "Refresh";
  refresh.style.cssText = "padding:6px 14px;border:1px solid #2e6b34;border-radius:8px;background:#fff;color:#2e6b34;cursor:pointer;";
  refresh.addEventListener("click", loadPendingPrices);
  head.appendChild(h);
  head.appendChild(refresh);
  const list = document.createElement("div");
  list.id = "pendingPriceList";
  panel.appendChild(head);
  panel.appendChild(list);
  document.getElementById("admin").appendChild(panel);
  return panel;
}

function pendingBtn(text, color) {
  const b = document.createElement("button");
  b.type = "button";
  b.textContent = text;
  b.style.cssText = "margin-right:8px;margin-top:8px;padding:6px 14px;border:0;border-radius:8px;color:#fff;cursor:pointer;background:" + color + ";";
  return b;
}

async function setPriceStatus(id, status, note) {
  try {
    const r = await fetch(
      PRICES_API + "/api/admin/prices/status?price_id=" + encodeURIComponent(id) + "&status=" + status,
      { method: "POST", headers: adminHeaders() }
    );
    const d = await r.json();
    if (!r.ok) {
      note.textContent = "Error: " + (d.message || r.status);
      return;
    }
    await loadPendingPrices();
    await loadMarketPrices();
  } catch (err) {
    note.textContent = err.message;
  }
}

async function loadPendingPrices() {
  ensurePendingPanel();
  const list = document.getElementById("pendingPriceList");
  try {
    const r = await fetch(PRICES_API + "/api/admin/prices/pending", { headers: adminHeaders() });
    const d = await r.json();
    list.innerHTML = "";
    if (!r.ok) {
      list.textContent = "Error: " + (d.message || r.status);
      return;
    }
    const items = d.prices || [];
    if (!items.length) {
      list.textContent = "No pending prices.";
      return;
    }
    items.forEach((p) => {
      const card = document.createElement("div");
      card.style.cssText = "border:1px solid #cfd8c4;border-radius:10px;padding:10px 14px;margin-top:10px;background:#f7faf2;";
      const line1 = document.createElement("div");
      line1.style.fontWeight = "600";
      line1.textContent = p.commodity_name_en + " | " + p.market_name_en + " | " + p.price_date;
      const line2 = document.createElement("div");
      line2.textContent =
        "Min \u20B9" + p.min_price + "  Modal \u20B9" + p.modal_price + "  Max \u20B9" + p.max_price +
        "  |  Grade: " + p.grade + "  |  Source: " + p.source;
      const note = document.createElement("div");
      note.style.marginTop = "6px";
      const ok = pendingBtn("Approve", "#2e6b34");
      const no = pendingBtn("Reject", "#a33a3a");
      ok.addEventListener("click", () => setPriceStatus(p.id, "approved", note));
      no.addEventListener("click", () => setPriceStatus(p.id, "rejected", note));
      card.appendChild(line1);
      card.appendChild(line2);
      card.appendChild(ok);
      card.appendChild(no);
      card.appendChild(note);
      list.appendChild(card);
    });
  } catch (err) {
    list.textContent = err.message;
  }
}

loadMarketPrices();
window.addEventListener("DOMContentLoaded", loadPendingPrices);

document.addEventListener("submit", async (e) => {
  if (e.target.id !== "adminForm") return;
  e.preventDefault();
  e.stopImmediatePropagation();

  const form = e.target;
  const f = Object.fromEntries(new FormData(form));
  const msg = document.getElementById("adminMessage");

  try {
    const r = await fetch(PRICES_API + "/api/admin/prices", {
      method: "POST",
      headers: adminHeaders(),
      body: JSON.stringify({
        market: f.market,
        commodity: f.crop,
        price: Number(f.price)
      })
    });
    const d = await r.json();
    if (r.ok) {
      msg.textContent = "Market price saved to database!";
      form.reset();
      await loadMarketPrices();
    } else {
      msg.textContent = "Error: " + (d.message || r.status);
    }
  } catch (err) {
    msg.textContent = err.message;
  }
}, true);

(function () {
  const ROOTS = "#farmerMatches,#buyerMatches,#farmerInterests,#buyerInterests,#pendingPrices,#farmerMessage,#buyerMessage,#adminMessage,#farmerForm,#buyerForm,#compareForm,#marketRows,#comparisonResult";
  const RULES = [
    [/^\s*Password\s*$/g, "கடவுச்சொல்"],
    [/^\s*Mobile number\s*$/g, "கைபேசி எண்"],
    [/^\s*Select crop\s*$/g, "பயிரைத் தேர்வு செய்க"],
    [/^\s*Select\s*$/g, "தேர்வு செய்க"],
    [/^\s*Variety \/ ரகம்\s*$/g, "ரகம்"],
    [/^\s*Grade \/ தரம்\s*$/g, "தரம்"],
    [/^\s*Use my location \/ என் இருப்பிடம்\s*$/g, "என் இருப்பிடம்"],
    [/^\s*Transport \/ போக்குவரத்து\s*$/g, "போக்குவரத்து"],
    [/^\s*Farmer delivers\s*$/g, "விவசாயி கொண்டு வருவார்"],
    [/^\s*Buyer pickup\s*$/g, "வாங்குபவர் எடுத்துச் செல்வார்"],
    [/^\s*Vehicle \/ வாகனம்\s*$/g, "வாகனம்"],
    [/^\s*Transport cost \(₹\)\s*$/g, "போக்குவரத்துச் செலவு (₹)"],
    [/^\s*From date \/ தொடக்க தேதி\s*$/g, "தொடக்க தேதி"],
    [/^\s*To date \/ இறுதி தேதி\s*$/g, "இறுதி தேதி"],
    [/^\s*Pickup radius \(km\) \/ தூரம்\s*$/g, "தூரம் (கி.மீ.)"],
    [/^\s*Farmer Register\s*$/g, "விவசாயி பதிவு"],
    [/^\s*Farmer Login\s*$/g, "விவசாயி உள்நுழைவு"],
    [/^\s*Buyer Register\s*$/g, "வாங்குபவர் பதிவு"],
    [/^\s*Buyer Login\s*$/g, "வாங்குபவர் உள்நுழைவு"],
    [/^\s*Salem\s*$/g, "சேலம்"],
    [/^\s*Attur\s*$/g, "ஆத்தூர்"],
    [/^\s*Rasipuram\s*$/g, "ராசிபுரம்"],
    [/^\s*Namakkal\s*$/g, "நாமக்கல்"],
    [/Salem Market/g, "சேலம் சந்தை"],
    [/Attur Market/g, "ஆத்தூர் சந்தை"],
    [/Rasipuram Market/g, "ராசிபுரம் சந்தை"],
    [/— Salem$/g, "— சேலம்"],
    [/— Attur$/g, "— ஆத்தூர்"],
    [/— Rasipuram$/g, "— ராசிபுரம்"],
    [/Matching buyers for your crop \((\d+)\)/g, "உங்கள் பயிருக்கு பொருந்தும் வாங்குபவர்கள் ($1)"],
    [/Matching farmers for your requirement \((\d+)\)/g, "உங்கள் தேவைக்கு பொருந்தும் விவசாயிகள் ($1)"],
    [/No matching buyers yet\. We will show them when a buyer posts a requirement\./g, "பொருந்தும் வாங்குபவர்கள் இன்னும் இல்லை. வாங்குபவர் கோரிக்கை பதிவிட்டால் இங்கே காட்டப்படும்."],
    [/No matching farmers yet\. They will appear when a farmer lists this crop\./g, "பொருந்தும் விவசாயிகள் இன்னும் இல்லை. விவசாயி இந்த பயிரை பதிவிட்டால் இங்கே தோன்றும்."],
    [/Match score: /g, "பொருத்த மதிப்பெண்: "],
    [/Wants (\d+)-(\d+) kg/g, "தேவை $1-$2 கிலோ"],
    [/(\d+) kg available/g, "$1 கிலோ உள்ளது"],
    [/Offer: /g, "வழங்கும் விலை: "],
    [/Asking: /g, "கேட்கும் விலை: "],
    [/Needed by: /g, "தேவைப்படும் நாள்: "],
    [/Harvest: /g, "அறுவடை: "],
    [/price not set/g, "விலை குறிப்பிடவில்லை"],
    [/\/kg/g, "/கிலோ"],
    [/^Show interest$/g, "ஆர்வம் தெரிவி"],
    [/^Interest sent$/g, "ஆர்வம் அனுப்பப்பட்டது"],
    [/Interest sent\. The other side must accept\./g, "ஆர்வம் அனுப்பப்பட்டது. மறுபக்கம் ஏற்க வேண்டும்."],
    [/Interest sent\. Waiting for the farmer to accept\./g, "ஆர்வம் அனுப்பப்பட்டது. விவசாயி ஏற்க காத்திருக்கிறது."],
    [/Interest sent\. Waiting for the buyer to accept\./g, "ஆர்வம் அனுப்பப்பட்டது. வாங்குபவர் ஏற்க காத்திருக்கிறது."],
    [/^Interest requests$/g, "ஆர்வ கோரிக்கைகள்"],
    [/^No interest requests yet\.$/g, "இன்னும் ஆர்வ கோரிக்கைகள் இல்லை."],
    [/^Refresh$/g, "புதுப்பி"],
    [/^Accept$/g, "ஏற்கவும்"],
    [/^Decline$/g, "மறுக்கவும்"],
    [/^View contact$/g, "தொடர்பு விவரம் காண்க"],
    [/Waiting for the farmer to accept\./g, "விவசாயி ஏற்க காத்திருக்கிறது."],
    [/Waiting for the buyer to accept\./g, "வாங்குபவர் ஏற்க காத்திருக்கிறது."],
    [/^Declined\.$/g, "மறுக்கப்பட்டது."],
    [/Status: pending/g, "நிலை: காத்திருப்பு"],
    [/Status: accepted/g, "நிலை: ஏற்கப்பட்டது"],
    [/Status: declined/g, "நிலை: மறுக்கப்பட்டது"],
    [/Started by: farmer/g, "தொடங்கியவர்: விவசாயி"],
    [/Started by: buyer/g, "தொடங்கியவர்: வாங்குபவர்"],
    [/Contact: (.*) \| Phone: (.*)/g, "தொடர்பு: $1 | தொலைபேசி: $2"],
    [/^Pending price approvals$/g, "அனுமதிக்கு காத்திருக்கும் விலைகள்"],
    [/^No pending prices\.$/g, "காத்திருக்கும் விலைகள் இல்லை."],
    [/^Approve$/g, "அனுமதி"],
    [/^Reject$/g, "நிராகரி"],
    [/Min ₹/g, "குறைந்தது ₹"],
    [/Modal ₹/g, "சராசரி ₹"],
    [/Max ₹/g, "அதிகபட்சம் ₹"],
    [/Grade: /g, "தரம்: "],
    [/Source: /g, "மூலம்: "],
    [/Crop listing saved to database!/g, "பயிர் விவரம் தரவுத்தளத்தில் சேமிக்கப்பட்டது!"],
    [/Buyer requirement saved to database!/g, "வாங்குபவர் கோரிக்கை தரவுத்தளத்தில் சேமிக்கப்பட்டது!"],
    [/Market price saved to database!/g, "சந்தை விலை தரவுத்தளத்தில் சேமிக்கப்பட்டது!"],
    [/Cannot reach backend\. Is the server running\?/g, "சர்வருடன் இணைக்க முடியவில்லை. சர்வர் இயங்குகிறதா?"],
    [/^Error: /g, "பிழை: "],
    [/Tomato/g, "தக்காளி"],
    [/Onion/g, "வெங்காயம்"],
    [/Brinjal/g, "கத்தரிக்காய்"],
    [/Potato/g, "உருளைக்கிழங்கு"],
    [/Carrot/g, "கேரட்"]
  ];

  const seen = new WeakMap();
  const lang = () => localStorage.getItem("agriLanguage") || "en";

  function toTamil(s) {
    let out = s;
    for (const [re, rep] of RULES) out = out.replace(re, rep);
    return out;
  }

  function processAll() {
    const ta = lang() === "ta";
    document.querySelectorAll(ROOTS).forEach((root) => {
      const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
      root.querySelectorAll("option:not([value])").forEach((o) => { o.value = o.textContent; });
      let node;
      while ((node = walker.nextNode())) {
        let rec = seen.get(node);
        if (!rec || node.nodeValue !== rec.shown) {
          rec = { orig: node.nodeValue, shown: node.nodeValue };
        }
        const target = ta ? toTamil(rec.orig) : rec.orig;
        if (node.nodeValue !== target) node.nodeValue = target;
        rec.shown = target;
        if (node.parentElement.tagName === "TD") node.parentElement.dataset.en = rec.orig;
        seen.set(node, rec);
      }
    });
  }

  let scheduled = false;
  const obs = new MutationObserver(() => {
    if (scheduled) return;
    scheduled = true;
    requestAnimationFrame(run);
  });
  function run() {
    scheduled = false;
    obs.disconnect();
    try { processAll(); } finally {
      obs.observe(document.body, { childList: true, subtree: true, characterData: true });
    }
  }

  window.addEventListener("DOMContentLoaded", () => {
    const sel = document.getElementById("languageSelect");
    if (sel) sel.addEventListener("change", () => setTimeout(run, 50));
    run();
  });
})();
window.addEventListener("DOMContentLoaded", () => {
  const box = document.createElement("form");
  box.innerHTML = '<input name="phone" placeholder="Admin phone" required> <input name="password" type="password" placeholder="Password" required> <button>Admin login</button> <span></span>';
  box.addEventListener("submit", async (e) => {
    e.preventDefault();
    const out = box.querySelector("span");
    try {
      await agriLogin(box.phone.value, box.password.value, "admin");
      box.password.value = "";
      out.textContent = "Logged in.";
      loadPendingPrices();
    } catch (err) {
      out.textContent = err.message;
    }
  });
  box.className = "form-card"; document.getElementById("adminForm").before(box);
});

// FR-05: 7 / 30 naal average price
function showTrend(prices) {
  const table = document.getElementById("marketRows").closest("table");
  let box = document.getElementById("priceTrend");
  if (!box) {
    box = document.createElement("table");
    box.id = "priceTrend";
    box.className = table.className;
    box.style.marginTop = "20px";
    table.after(box);
    document.getElementById("languageSelect").addEventListener("change", loadMarketPrices);
  }
  const ta = localStorage.getItem("agriLanguage") === "ta";
  const groups = {};
  prices.forEach((p) => {
    const key = p.commodity_name_en + "|" + p.market_name_en + "|" + p.grade;
    (groups[key] = groups[key] || []).push(p);
  });
  const average = (list, days) => {
    const recent = list.filter((p) => Date.now() - Date.parse(p.price_date) < days * 86400000);
    if (!recent.length) return "-";
    const sum = recent.reduce((total, p) => total + Number(p.modal_price), 0);
    return "\u20B9" + (sum / recent.length).toFixed(2) + " (" + recent.length + ")";
  };
  const row = (values, tag) => {
    const tr = box.insertRow();
    values.forEach((v) => {
      const cell = document.createElement(tag);
      cell.textContent = v;
      tr.appendChild(cell);
    });
  };
  box.innerHTML = "";
  row(ta ? ["பயிர்", "சந்தை", "7 நாள் சராசரி", "30 நாள் சராசரி"]
         : ["Crop", "Market", "7-day average", "30-day average"], "th");
  Object.keys(groups).sort().forEach((key) => {
    const list = groups[key];
    row([
      ta ? list[0].commodity_name_ta : list[0].commodity_name_en,
      ta ? list[0].market_name_ta : list[0].market_name_en,
      average(list, 7),
      average(list, 30)
    ], "td");
  });
}

// Admin CSV import: market,commodity,price
async function importPriceCsv(text) {
  const lines = text.replace(/^\uFEFF/, "").split(/\r?\n/).map((l) => l.trim());
  if ((lines[0] || "").replace(/\s/g, "").toLowerCase() !== "market,commodity,price") {
    return "First line must be: market,commodity,price";
  }
  let saved = 0;
  const errors = [];
  for (let i = 1; i < lines.length; i++) {
    if (!lines[i]) continue;
    const cells = lines[i].split(",").map((c) => c.trim());
    const price = Number(cells[2]);
    if (cells.length !== 3 || !cells[0] || !cells[1] || !(price > 0)) {
      errors.push("Line " + (i + 1) + ": wrong format");
      continue;
    }
    try {
      const r = await fetch(PRICES_API + "/api/admin/prices", {
        method: "POST",
        headers: adminHeaders(),
        body: JSON.stringify({ market: cells[0], commodity: cells[1], price: price })
      });
      const d = await r.json();
      if (r.ok) saved++;
      else errors.push("Line " + (i + 1) + ": " + (d.message || r.status));
    } catch (err) {
      errors.push("Line " + (i + 1) + ": " + err.message);
    }
  }
  return ["Saved: " + saved + ", Failed: " + errors.length].concat(errors).join("\n");
}

window.addEventListener("DOMContentLoaded", () => {
  const box = document.createElement("div");
  box.className = "form-card";
  box.innerHTML = '<h3>CSV price import</h3><p>market,commodity,price</p><input type="file" accept=".csv"> <p style="white-space:pre-line"></p>';
  const input = box.querySelector("input");
  const out = box.querySelectorAll("p")[1];
  input.addEventListener("change", async () => {
    const file = input.files[0];
    if (!file) return;
    if (confirm("Publish prices from " + file.name + "?")) {
      input.disabled = true;
      out.textContent = "Saving...";
      out.textContent = await importPriceCsv(await file.text());
      input.disabled = false;
      await loadMarketPrices();
    }
    input.value = "";
  });
  document.getElementById("adminForm").after(box);
});

// FR-11: offline-la pazhaiya copy-na neram kaattum
function showOfflineNote(headers) {
  const table = document.getElementById("marketRows").closest("table");
  let note = document.getElementById("offlineNote");
  if (!note) {

    note = document.createElement("p");
    note.id = "offlineNote";
    note.style.cssText = "color:#a33a3a;font-weight:600";
    table.before(note);
  }
  note.hidden = headers.get("x-from-cache") !== "1";
  if (note.hidden) return;
  const ta = localStorage.getItem("agriLanguage") === "ta";
  const time = new Date(headers.get("date")).toLocaleString("en-IN");
  note.textContent = (ta ? "இணைப்பு இல்லை. விலைகள் எடுத்த நேரம்: " : "Offline. Prices as of ") + time;
}
window.addEventListener("online", loadMarketPrices);
window.addEventListener("offline", loadMarketPrices);

// FR-04: market fee (100 bps = 1%)
async function loadMarketFees(rows) {
  window.marketFeeBps = window.marketFeeBps || {};
  for (const crop of new Set(rows.map((p) => p.commodity_name_en))) {
    try {
      const r = await fetch(PRICES_API + "/api/prices/net?commodity=" + encodeURIComponent(crop));
      const d = await r.json();
      (d.markets || []).forEach((m) => { window.marketFeeBps[m.market_name_en] = m.fee_bps; });
    } catch (err) {
      console.log("Could not load market fee", err);
    }
  }
}
