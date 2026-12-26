const API = "";
function buyerHeaders() {
  return agriHeaders("buyer");
}

function ensureInterestPanel() {
  let panel = document.getElementById("buyerInterests");
  if (panel) return panel;
  panel = document.createElement("div");
  panel.id = "buyerInterests";
  panel.style.cssText = "margin-top:24px;padding:16px;border:1px solid #cfd8c4;border-radius:12px;background:#fff;";
  const head = document.createElement("div");
  head.style.cssText = "display:flex;justify-content:space-between;align-items:center;";
  const h = document.createElement("h3");
  h.textContent = "Interest requests";
  const refresh = document.createElement("button");
  refresh.type = "button";
  refresh.textContent = "Refresh";
  refresh.style.cssText = "padding:6px 14px;border:1px solid #2e6b34;border-radius:8px;background:#fff;color:#2e6b34;cursor:pointer;";
  refresh.addEventListener("click", loadInterests);
  head.appendChild(h);
  head.appendChild(refresh);
  const list = document.createElement("div");
  list.id = "buyerInterestList";
  panel.appendChild(head);
  panel.appendChild(list);
  document.getElementById("buyer").appendChild(panel);
  return panel;
}

function smallBtn(text, color) {
  const b = document.createElement("button");
  b.type = "button";
  b.textContent = text;
  b.style.cssText = "margin-right:8px;margin-top:8px;padding:6px 14px;border:0;border-radius:8px;color:#fff;cursor:pointer;background:" + color + ";";
  return b;
}

async function interestAction(kind, id, note) {
  try {
    const r = await fetch(API + "/api/interests/" + kind + "?interest_id=" + encodeURIComponent(id), {
      method: "POST",
      headers: buyerHeaders()
    });
    const d = await r.json();
    if (!r.ok) {
      note.textContent = "Error: " + (d.message || r.status);
      return;
    }
    loadInterests();
  } catch (err) {
    note.textContent = "Cannot reach backend. Is the server running?";
  }
}

async function showContact(id, note) {
  try {
    const r = await fetch(API + "/api/interests/contact?interest_id=" + encodeURIComponent(id), {
      headers: buyerHeaders()
    });
    const d = await r.json();
    note.textContent = r.ok
      ? "Contact: " + d.name + " | Phone: " + d.phone
      : "Error: " + (d.message || r.status);
  } catch (err) {
    note.textContent = "Cannot reach backend. Is the server running?";
  }
}

async function loadInterests() {
  ensureInterestPanel();
  const list = document.getElementById("buyerInterestList");
  try {
    const r = await fetch(API + "/api/interests", { headers: buyerHeaders() });
    const d = await r.json();
    list.innerHTML = "";
    const items = d.interests || [];
    if (!items.length) {
      list.textContent = "No interest requests yet.";
      return;
    }
    items.forEach((it) => {
      const card = document.createElement("div");
      card.style.cssText = "border:1px solid #cfd8c4;border-radius:10px;padding:10px 14px;margin-top:10px;background:#f7faf2;";
      const line = document.createElement("div");
      line.style.fontWeight = "600";
      line.textContent = it.commodity_name_en + "  |  Status: " + it.status + "  |  Started by: " + it.initiated_by;
      card.appendChild(line);

      const note = document.createElement("div");
      note.style.marginTop = "6px";

      if (it.status === "pending" && !it.buyer_accepted) {
        const ok = smallBtn("Accept", "#2e6b34");
        const no = smallBtn("Decline", "#a33a3a");
        ok.addEventListener("click", () => interestAction("accept", it.id, note));
        no.addEventListener("click", () => interestAction("decline", it.id, note));
        card.appendChild(ok);
        card.appendChild(no);
      } else if (it.status === "pending") {
        note.textContent = "Waiting for the farmer to accept.";
      } else if (it.status === "accepted") {
        const c = smallBtn("View contact", "#2e6b34");
        c.addEventListener("click", () => showContact(it.id, note));
        card.appendChild(c);
      } else if (it.status === "declined") {
        note.textContent = "Declined.";
      }
      card.appendChild(note);
      list.appendChild(card);
    });
  } catch (err) {
    list.textContent = "Cannot reach backend. Is the server running?";
  }
}

function addInterestBtnBuyer(card, listingId, demandId) {
  const btn = document.createElement("button");
  btn.type = "button";
  btn.textContent = "Show interest";
  btn.style.cssText =
    "margin-top:8px;padding:6px 14px;border:0;border-radius:8px;background:#2e6b34;color:#fff;cursor:pointer;";
  const note = document.createElement("div");
  note.style.marginTop = "6px";

  btn.addEventListener("click", async () => {
    btn.disabled = true;
    try {
      const r = await fetch(API + "/api/interests", {
        method: "POST",
        headers: buyerHeaders(),
        body: JSON.stringify({ listing_id: listingId, demand_id: demandId })
      });
      const d = await r.json();
      if (r.ok) {
        btn.textContent = "Interest sent";
        note.textContent = d.message || "Interest sent. Waiting for the farmer to accept.";
        loadInterests();
      } else {
        note.textContent = "Error: " + (d.message || r.status);
        btn.disabled = false;
      }
    } catch (err) {
      note.textContent = "Cannot reach backend. Is the server running?";
      btn.disabled = false;
    }
  });

  card.appendChild(btn);
  card.appendChild(note);
}

function showFarmerMatches(demandId, matches) {
  let box = document.getElementById("buyerMatches");
  if (!box) {
    box = document.createElement("div");
    box.id = "buyerMatches";
    box.style.marginTop = "14px";
    document.getElementById("buyerMessage").after(box);
  }
  box.innerHTML = "";

  const title = document.createElement("h4");
  title.textContent = matches.length
    ? "Matching farmers for your requirement (" + matches.length + ")"
    : "No matching farmers yet. They will appear when a farmer lists this crop.";
  box.appendChild(title);

  matches.forEach((m) => {
    const card = document.createElement("div");
    card.style.cssText =
      "border:1px solid #cfd8c4;border-radius:10px;padding:10px 14px;margin-top:8px;background:#f7faf2;";
    const line1 = document.createElement("div");
    line1.style.fontWeight = "600";
    line1.textContent = m.farmer_name + " (" + m.village + ")  |  Match score: " + m.score + "/100";
    const line2 = document.createElement("div");
    const price = m.asking_price ? "\u20B9" + m.asking_price + "/kg" : "price not set";
    line2.textContent =
      m.quantity_kg + " kg available  |  Asking: " + price + "  |  Harvest: " + m.harvest_date +
      (m.variety ? "  |  Variety: " + m.variety : "") + (m.grade ? "  |  Grade: " + m.grade : "");
    if (m.transport_mode) card.appendChild(makeEl("div", "Transport: " + (m.transport_mode === "farmer_delivers" ? "Farmer delivers" : "Buyer pickup") + (m.vehicle_type ? " | " + m.vehicle_type : "") + (m.transport_cost != null ? " | \u20B9" + m.transport_cost : "")));
    card.appendChild(line1);
    card.appendChild(line2);
    addInterestBtnBuyer(card, m.listing_id, demandId);
    box.appendChild(card);
  });
}

document.addEventListener("submit", async (e) => {
  if (e.target.id !== "buyerForm") return;
  e.preventDefault();
  e.stopImmediatePropagation();

  const form = e.target;
  const f = Object.fromEntries(new FormData(form));
  const msg = document.getElementById("buyerMessage");
  const qty = parseInt(f.quantity, 10);

  const d = new Date();
  d.setDate(d.getDate() + 7);

  const body = {
    commodity: f.crop,
    qty_min_kg: qty,
    qty_max_kg: qty,
    needed_by: f.needed_by || d.toISOString().slice(0, 10)
  };
  if (f.needed_from) body.needed_from = f.needed_from;
  if (f.radius) {
    body.radius_km = Number(f.radius);
    try { Object.assign(body, await myLocation()); }
    catch (err) { msg.textContent = "Error: location not available. Allow it or clear the radius."; return; }
  }
  if (f.price) body.offer_price = Number(f.price);

  try {
    const r = await fetch(API + "/api/demands", {
      method: "POST",
      headers: buyerHeaders(),
      body: JSON.stringify(body)
    });
    const data = await r.json();
    if (!r.ok) {
      msg.textContent = "Error: " + (data.message || r.status);
      return;
    }
    msg.textContent = "Buyer requirement saved to database!";
    form.reset();

    const mr = await fetch(
      API + "/api/matches/demand?demand_id=" + encodeURIComponent(data.id),
      { headers: buyerHeaders() }
    );
    const md = await mr.json();
    if (mr.ok) showFarmerMatches(data.id, md.matches || []);
  } catch (err) {
    msg.textContent = err.message || "Cannot reach backend. Is the server running?";
  }
}, true);

let buyerPreviousInterestIds = new Set();
let buyerFirstInterestLoad = true;

async function refreshBuyerInterests() {
  try {
    const r = await fetch(API + "/api/interests", {
      headers: buyerHeaders()
    });
    if (!r.ok) return;

    const d = await r.json();
    const items = d.interests || [];

    if (!buyerFirstInterestLoad) {
      const newItems = items.filter(
        (it) => !buyerPreviousInterestIds.has(it.id)
      );

      if (newItems.length > 0) {
        alert("AgriBridge: New farmer interest received!");
      }
    }

    buyerPreviousInterestIds = new Set(items.map((it) => it.id));
    buyerFirstInterestLoad = false;

    await loadInterests();
  } catch (err) {
    console.error("Buyer interest refresh failed:", err);
  }
}

window.addEventListener("DOMContentLoaded", () => {
  refreshBuyerInterests();
  setInterval(refreshBuyerInterests, 5000);
});

function makeEl(tag, text) {
  const el = document.createElement(tag);
  el.textContent = text;
  return el;
}

function myLocation() {
  return new Promise((resolve, reject) => navigator.geolocation.getCurrentPosition(
    (p) => resolve({ lat: p.coords.latitude, lon: p.coords.longitude }), reject, { timeout: 10000 }));
}
