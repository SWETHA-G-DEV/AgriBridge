// AgriBridge offline queue. Load after auth.js, before backend.js and farmer.js.
(function () {
  const KEY = "agribridge_outbox";
  const ROLES = { "/api/listings": "farmer", "/api/demands": "buyer" };
  const realFetch = window.fetch.bind(window);
  const read = () => { try { return JSON.parse(localStorage.getItem(KEY) || "[]"); } catch { return []; } };
  const write = (q) => localStorage.setItem(KEY, JSON.stringify(q));

  let bar;
  function status(text) {
    if (!bar) return;
    const waiting = read().length;
    const parts = [];
    if (!navigator.onLine) parts.push("Internet illai (offline)");
    if (waiting) parts.push(waiting + " entry anuppa kaathirukku");
    if (text) parts.push(text);
    bar.textContent = parts.join(" | ");
    bar.style.display = parts.length ? "block" : "none";
  }

  window.fetch = async function (input, options = {}) {
    try {
      return await realFetch(input, options);
    } catch (error) {
      const path = new URL(input.url || input, location.href).pathname;
      const role = ROLES[path];
      const session = role && getAgriSession(role);
      if (options.method !== "POST" || !session) throw new Error("Server-ai thodarbu kolla mudiyala: " + path);

      const q = read();
      if (!q.some((e) => e.path === path && e.body === options.body && e.userId === session.user.id)) {
        q.push({ path, role, userId: session.user.id, body: options.body });
        write(q);
      }
      status();
      return new Response(
        JSON.stringify({ message: "Internet illai. Phone-la save aayiduchu; net vandhadhum anuppum." }),
        { status: 503, headers: { "Content-Type": "application/json" } }
      );
    }
  };

  let sending = false;
  async function flush() {
    if (sending || !navigator.onLine) return;
    sending = true;
    let note = "";
    for (const entry of read()) {
      const session = getAgriSession(entry.role);
      if (!session || session.user.id !== entry.userId) continue;
      try {
        const r = await realFetch(entry.path, {
          method: "POST",
          headers: agriHeaders(entry.role),
          body: entry.body
        });
        // Login expired or server problem: keep it and try later.
        if (r.status === 401 || r.status >= 500) continue;
        if (r.ok) note = "Save panna entry anuppiyaachu ✅";
        else note = "Oru entry reject aachu: " + ((await r.json().catch(() => ({}))).message || r.status);
        write(read().filter((e) => !(e.path === entry.path && e.body === entry.body && e.userId === entry.userId)));
      } catch {
        break;
      }
    }
    sending = false;
    status(note);
  }

  window.addEventListener("DOMContentLoaded", () => {
    bar = document.createElement("div");
    bar.style.cssText = "position:sticky;top:0;z-index:9998;padding:10px;text-align:center;background:#fff3cd;color:#3d2f00;";
    document.body.prepend(bar);
    status();
    flush();
    setInterval(flush, 15000);
  });
  window.addEventListener("online", flush);
  window.addEventListener("offline", () => status());
})();
