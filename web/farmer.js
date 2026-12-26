const API_URL = "";
function farmerHeaders() {
  return agriHeaders("farmer");
}

function ensureFarmerPanel() {
  let panel = document.getElementById("farmerInterests");
  if (panel) return panel;
  panel = document.createElement("div");
  panel.id = "farmerInterests";
  panel.style.cssText = "margin-top:24px;padding:16px;border:1px solid #cfd8c4;border-radius:12px;background:#fff;";
  const head = document.createElement("div");
  head.style.cssText = "display:flex;justify-content:space-between;align-items:center;";
  const h = document.createElement("h3");
  h.textContent = "Interest requests";
  const refresh = document.createElement("button");
  refresh.type = "button";
  refresh.textContent = "Refresh";
  refresh.style.cssText = "padding:6px 14px;border:1px solid #2e6b34;border-radius:8px;background:#fff;color:#2e6b34;cursor:pointer;";
  refresh.addEventListener("click", loadFarmerInterests);
  head.appendChild(h);
  head.appendChild(refresh);
  const list = document.createElement("div");
  list.id = "farmerInterestList";
  panel.appendChild(head);
  panel.appendChild(list);
  document.getElementById("farmer").appendChild(panel);
  return panel;
}

function farmerBtn(text, color) {
  const b = document.createElement("button");
  b.type = "button";
  b.textContent = text;
  b.style.cssText = "margin-right:8px;margin-top:8px;padding:6px 14px;border:0;border-radius:8px;color:#fff;cursor:pointer;background:" + color + ";";
  return b;
}

async function farmerInterestAction(kind, id, note) {
  try {
    const r = await fetch(API_URL + "/api/interests/" + kind + "?interest_id=" + encodeURIComponent(id), {
      method: "POST",
      headers: farmerHeaders()
    });
    const d = await r.json();
    if (!r.ok) {
      note.textContent = "Error: " + (d.message || r.status);
      return;
    }
    loadFarmerInterests();
  } catch (err) {
    note.textContent = "Cannot reach backend. Is the server running?";
  }
}

async function farmerShowContact(id, note) {
  try {
    const r = await fetch(API_URL + "/api/interests/contact?interest_id=" + encodeURIComponent(id), {
      headers: farmerHeaders()
    });
    const d = await r.json();
    note.textContent = r.ok
      ? "Contact: " + d.name + " | Phone: " + d.phone
      : "Error: " + (d.message || r.status);
  } catch (err) {
    note.textContent = "Cannot reach backend. Is the server running?";
  }
}

async function loadFarmerInterests() {
  ensureFarmerPanel();
  const list = document.getElementById("farmerInterestList");
  try {
    const r = await fetch(API_URL + "/api/interests", { headers: farmerHeaders() });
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

      if (it.status === "pending" && !it.farmer_accepted) {
        const ok = farmerBtn("Accept", "#2e6b34");
        const no = farmerBtn("Decline", "#a33a3a");
        ok.addEventListener("click", () => farmerInterestAction("accept", it.id, note));
        no.addEventListener("click", () => farmerInterestAction("decline", it.id, note));
        card.appendChild(ok);
        card.appendChild(no);
      } else if (it.status === "pending") {
        note.textContent = "Waiting for the buyer to accept.";
      } else if (it.status === "accepted") {
        const c = farmerBtn("View contact", "#2e6b34");
        c.addEventListener("click", () => farmerShowContact(it.id, note));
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

function addInterestBtn(card, listingId, demandId) {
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
      const r = await fetch(API_URL + "/api/interests", {
        method: "POST",
        headers: farmerHeaders(),
        body: JSON.stringify({ listing_id: listingId, demand_id: demandId })
      });
      const d = await r.json();
      if (r.ok) {
        btn.textContent = "Interest sent";
        note.textContent = d.message || "Interest sent. Waiting for the buyer to accept.";
        loadFarmerInterests();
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

function showMatches(listingId, matches) {
  let box = document.getElementById("farmerMatches");
  if (!box) {
    box = document.createElement("div");
    box.id = "farmerMatches";
    box.style.marginTop = "14px";
    document.getElementById("farmerMessage").after(box);
  }
  box.innerHTML = "";

  const title = document.createElement("h4");
  title.textContent = matches.length
    ? "Matching buyers for your crop (" + matches.length + ")"
    : "No matching buyers yet. We will show them when a buyer posts a requirement.";
  box.appendChild(title);

  matches.forEach((m) => {
    const card = document.createElement("div");
    card.style.cssText =
      "border:1px solid #cfd8c4;border-radius:10px;padding:10px 14px;margin-top:8px;background:#f7faf2;";
    const line1 = document.createElement("div");
    line1.style.fontWeight = "600";
    line1.textContent = m.buyer_name + "  |  Match score: " + m.score + "/100";
    const line2 = document.createElement("div");
    const offer = m.offer_price ? "\u20B9" + m.offer_price + "/kg" : "price not set";
    line2.textContent =
      "Wants " + m.qty_min_kg + "-" + m.qty_max_kg + " kg  |  Offer: " + offer + "  |  Needed by: " + m.needed_by;
    card.appendChild(line1);
    card.appendChild(line2);
    addInterestBtn(card, listingId, m.demand_id);
    box.appendChild(card);
  });
}

document.addEventListener("submit", async (e) => {
  if (e.target.id !== "farmerForm") return;
  e.preventDefault();
  e.stopImmediatePropagation();

  const form = e.target;
  const f = Object.fromEntries(new FormData(form));
  const msg = document.getElementById("farmerMessage");


  const body = {
    commodity: f.crop,
    quantity_kg: parseInt(f.quantity, 10),
    village: f.location,
    harvest_date: f.date || new Date().toISOString().slice(0, 10)
  };
  if (f.variety) body.variety = f.variety;
  if (f.grade) body.grade = f.grade;
  if (f.price) body.asking_price = Number(f.price);
  if (f.transport_mode) body.transport_mode = f.transport_mode;
  if (f.vehicle_type) body.vehicle_type = f.vehicle_type;
  if (f.transport_cost) body.transport_cost = Number(f.transport_cost);

  if (f.use_location) {
    try { Object.assign(body, await myLocation()); }
    catch (err) { msg.textContent = "Error: location not available. Allow it or untick the box."; return; }
  }

  try {
    const r = await fetch(API_URL + "/api/listings", {
      method: "POST",
      headers: farmerHeaders(),
      body: JSON.stringify(body)
    });
    const data = await r.json();
    if (!r.ok) {
      msg.textContent = "Error: " + (data.message || r.status);
      return;
    }
    msg.textContent = "Crop listing saved to database!";
    form.reset();

    const mr = await fetch(
      API_URL + "/api/matches/listing?listing_id=" + encodeURIComponent(data.id),
      { headers: farmerHeaders() }
    );
    const md = await mr.json();
    if (mr.ok) showMatches(data.id, md.matches || []);
  } catch (err) {
    msg.textContent = err.message || "Cannot reach backend. Is the server running?";
  }
}, true);

let farmerPreviousInterestIds = new Set();
let farmerFirstInterestLoad = true;

// data maarina mattum list reload aagum
let farmerLastSig = "";

async function refreshFarmerInterests() {
  try {
    const r = await fetch(API_URL + "/api/interests", {
      headers: farmerHeaders()
    });
    if (!r.ok) return;

    const d = await r.json();
    const items = d.interests || [];

    if (!farmerFirstInterestLoad) {
      const newItems = items.filter(
        (it) => !farmerPreviousInterestIds.has(it.id)
      );

      if (newItems.length > 0) {
        alert("AgriBridge: New buyer interest received!");
      }
    }

    farmerPreviousInterestIds = new Set(items.map((it) => it.id));
    farmerFirstInterestLoad = false;

    const sig = JSON.stringify(items); if (sig !== farmerLastSig) { await loadFarmerInterests(); farmerLastSig = sig; }
  } catch (err) {
    console.error("Farmer interest refresh failed:", err);
  }
}

window.addEventListener("DOMContentLoaded", () => {
  refreshFarmerInterests();
  setInterval(refreshFarmerInterests, 5000);
});
