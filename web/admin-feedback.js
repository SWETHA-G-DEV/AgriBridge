// Show feedback on the admin page after admin login.
window.addEventListener("DOMContentLoaded", () => {
  const page = document.getElementById("admin");
  if (!page) return;
  const box = document.createElement("div");
  box.className = "form-card";
  page.appendChild(box);

  async function load() {
    if (!getAgriSession("admin")) {
      box.textContent = "Feedback பார்க்க admin login செய்யுங்கள்.";
      return;
    }
    try {
      const r = await fetch("/api/feedback", { headers: agriHeaders("admin") });
      if (!r.ok) throw new Error();
      const { feedback } = await r.json();
      box.textContent = feedback.length ? "பயனர் கருத்துகள்" : "இன்னும் கருத்துகள் இல்லை.";
      feedback.forEach((f) => {
        const line = document.createElement("p");
        line.textContent = "★".repeat(f.rating) + " " + f.comment;
        box.appendChild(line);
      });
    } catch {
      box.textContent = "Feedback எடுக்க முடியவில்லை. மறுபடி admin login செய்யுங்கள்.";
    }
  }
  load();
  setInterval(() => { if (!document.hidden && page.classList.contains("active")) load(); }, 15000);
});
