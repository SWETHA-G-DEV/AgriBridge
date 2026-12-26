// AgriBridge voice: ask a crop price in Tamil or English.
(function () {
  const CROPS = {
    Tomato: ["தக்காளி", "tomato", "thakkali"],
    Onion: ["வெங்காயம்", "onion", "vengayam"],
    Potato: ["உருளை", "potato", "urulai"]
  };

  window.addEventListener("DOMContentLoaded", () => {
    const panel = document.createElement("div");
    panel.style.cssText = "position:fixed;right:12px;bottom:12px;max-width:300px;z-index:10000;text-align:right;";
    const btn = document.createElement("button");
    btn.type = "button";
    btn.textContent = "🎤 விலை கேளுங்கள்";
    btn.style.cssText = "min-height:52px;padding:0 20px;font-size:18px;";
    const out = document.createElement("div");
    out.style.cssText = "margin-top:8px;white-space:pre-line;background:#fff;color:#1b2a16;border-radius:10px;padding:0 10px;";
    panel.append(btn, out);
    document.body.prepend(panel);

    function reply(text) {
      out.textContent = text;
      if (window.speechSynthesis) {
        const u = new SpeechSynthesisUtterance(text);
        u.lang = "ta-IN";
        speechSynthesis.cancel();
        speechSynthesis.speak(u);
      }
    }

    async function answer(said) {
      const text = said.toLowerCase();
      const crop = Object.keys(CROPS).find((c) => CROPS[c].some((w) => text.includes(w)));
      if (!crop) return reply("பயிர் புரியவில்லை. தக்காளி, வெங்காயம் அல்லது உருளைக்கிழங்கு என்று சொல்லுங்கள்.");
      try {
        const r = await fetch("/api/prices?status=approved&commodity=" + crop);
        const { prices = [] } = await r.json();
        if (!prices.length) return reply(CROPS[crop][0] + " விலை இன்னும் சேர்க்கப்படவில்லை.");
        // Latest entry per market.
        const latest = {};
        prices.forEach((p) => {
          const old = latest[p.market_name_en];
          if (!old || p.price_date > old.price_date) latest[p.market_name_en] = p;
        });
        reply(Object.values(latest).map((p) =>
          (p.market_name_ta || p.market_name_en) + ": ஒரு கிலோ " + p.modal_price +
          " ரூபாய் (" + p.price_date + ")").join("\n"));
      } catch {
        reply("விலை எடுக்க முடியவில்லை. Internet பாருங்கள்.");
      }
    }

    const Recognition = window.SpeechRecognition || window.webkitSpeechRecognition;
    btn.addEventListener("click", () => {
      if (!Recognition) return reply("இந்த browser-ல் voice வேலை செய்யாது. Chrome பயன்படுத்துங்கள்.");
      const rec = new Recognition();
      rec.lang = "ta-IN";
      rec.onresult = (e) => answer(e.results[0][0].transcript);
      rec.onerror = (e) => { out.textContent = "Voice error: " + e.error; };
      rec.onend = () => { btn.disabled = false; };
      btn.disabled = true;
      out.textContent = "கேட்கிறேன்...";
      rec.start();
    });
  });
})();
