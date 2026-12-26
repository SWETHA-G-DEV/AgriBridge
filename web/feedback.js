// Ask each logged-in user for feedback once.
window.addEventListener("DOMContentLoaded", () => {
  const timer = setInterval(() => {
    const role = ["farmer", "buyer"].find((r) => getAgriSession(r));
    if (!role) return;
    const key = "agribridge_feedback_" + getAgriSession(role).user.id;
    clearInterval(timer);
    if (localStorage.getItem(key)) return;
    const box = document.createElement("div");
    box.style.cssText = "position:fixed;left:12px;top:12px;max-width:320px;z-index:10001;background:#fff;color:#1e3027;border:2px solid #2e6b34;border-radius:12px;padding:12px;";
    box.innerHTML = '<b>AgriBridge எப்படி இருந்தது?</b><br><select><option value="">மதிப்பீடு</option><option value="5">★★★★★</option><option value="4">★★★★</option><option value="3">★★★</option><option value="2">★★</option><option value="1">★</option></select><br><textarea maxlength="500" placeholder="உங்கள் கருத்து"></textarea><br><button type="button">அனுப்பு</button> <button type="button">பிறகு</button><p></p>';
    const [send, later] = box.querySelectorAll("button");
    later.onclick = () => box.remove();
    send.onclick = async () => {
      const message = box.querySelector("p");
      const rating = Number(box.querySelector("select").value);
      if (!rating) return (message.textContent = "Star தேர்ந்தெடுங்கள்.");
      try {
        const r = await fetch("/api/feedback", {
          method: "POST",
          headers: agriHeaders(role),
          body: JSON.stringify({ rating, comment: box.querySelector("textarea").value })
        });
        if (!r.ok) throw new Error();
        localStorage.setItem(key, "1");
        box.textContent = "நன்றி!";
        setTimeout(() => box.remove(), 2000);
      } catch {
        message.textContent = "அனுப்ப முடியவில்லை. பிறகு முயற்சிக்கவும்.";
      }
    };
    document.body.appendChild(box);
  }, 30000);
});
