// AgriBridge notifications. Load after auth.js.
(function () {
  const box = document.createElement("div");
  box.style.cssText = "position:fixed;left:12px;right:12px;bottom:12px;max-width:420px;margin:auto;max-height:60vh;overflow:auto;z-index:9999;";

  const seenKey = (s) => "agribridge_seen_" + s.user.id;
  function readSeen(s) {
    try { return new Set(JSON.parse(localStorage.getItem(seenKey(s)) || "[]")); }
    catch { return new Set(); }
  }
  function markSeen(s, key) {
    const set = readSeen(s);
    set.add(key);
    try { localStorage.setItem(seenKey(s), JSON.stringify([...set])); } catch {}
  }

  async function api(s, path, options = {}) {
    const r = await fetch(path, {
      ...options,
      headers: { "Content-Type": "application/json", Authorization: "Bearer " + s.token }
    });
    const d = await r.json();
    if (!r.ok) throw new Error(d.message || "Error " + r.status);
    return d;
  }

  const shown = new Set();
  function show(s, key, text, action) {
    if (shown.has(key) || readSeen(s).has(key)) return;
    shown.add(key);

    const card = document.createElement("div");
    card.style.cssText = "background:#fff;color:#1b2a16;border:2px solid #2e6b34;border-radius:12px;padding:12px;margin-top:8px;";
    const line = document.createElement("div");
    line.textContent = text;
    card.appendChild(line);

    function button(label, onClick) {
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = label;
      b.style.cssText = "min-height:48px;padding:0 16px;margin:8px 8px 0 0;";
      b.addEventListener("click", onClick);
      card.appendChild(b);
    }
    if (action) {
      button(action.label, async () => {
        try {
          await action.run();
          markSeen(s, key);
          line.textContent = "அனுப்பப்பட்டது. Farmer பதிலுக்கு காத்திருக்கவும்.";
        } catch (e) {
          line.textContent = e.message;
        }
      });
    }
    button("சரி", () => { markSeen(s, key); card.remove(); });
    box.appendChild(card);

    if (window.Notification && Notification.permission === "granted" && navigator.serviceWorker) {
      navigator.serviceWorker.ready.then((reg) => reg.showNotification("AgriBridge", { body: text }));
    }
  }

  async function check(role) {
    const s = getAgriSession(role);
    if (!s || !s.token || !s.user) return;

    const { interests = [] } = await api(s, "/api/interests");
    interests.forEach((it) => {
      if (it.status !== "accepted" && it.status !== "declined") return;
      const what = it.commodity_name_ta || it.commodity_name_en;
      const result = it.status === "accepted" ? "ஏற்கப்பட்டது ✅" : "நிராகரிக்கப்பட்டது";
      show(s, it.id + it.status, what + " request " + result);
    });

    if (role !== "buyer") return;
    const { demands = [] } = await api(s, "/api/demands");
    for (const d of demands.filter((x) => x.buyer_name === s.user.name)) {
      const { matches = [] } = await api(s, "/api/matches/demand?demand_id=" + encodeURIComponent(d.id));
      matches.forEach((m) => {
        if (interests.some((i) => i.listing_id === m.listing_id && i.demand_id === d.id)) return;
        show(s, d.id + m.listing_id,
          "புதிய பயிர்: " + (d.commodity_name_ta || d.commodity_name_en) + ", " +
          m.quantity_kg + " kg, " + m.village + " (" + m.farmer_name + ")",
          {
            label: "Accept",
            run: () => api(s, "/api/interests", {
              method: "POST",
              body: JSON.stringify({ listing_id: m.listing_id, demand_id: d.id })
            })
          });
      });
    }
  }

  let busy = false;
  async function tick() {
    if (busy) return;
    busy = true;
    for (const role of ["farmer", "buyer"]) {
      try { await check(role); } catch (e) { console.error("notify:", e); }
    }
    busy = false;
  }

  window.addEventListener("DOMContentLoaded", () => {
    document.body.appendChild(box);
    // Phone permission is asked on the first tap.
    document.addEventListener("click", () => {
      if (window.Notification && Notification.permission === "default") Notification.requestPermission();
    }, { once: true });
    tick();
    setInterval(() => { if (!document.hidden) tick(); }, 20000);
  });
})();
