const AUTH_API = "";

function getAgriSession(role) {
  try {
    return JSON.parse(
      localStorage.getItem("agribridge_session_" + role) || "null"
    );
  } catch {
    return null;
  }
}

function agriHeaders(role) {
  const session = getAgriSession(role);

  if (!session || !session.token || !session.user ||
      session.user.role !== role) {
    throw new Error("Please login as " + role + " first.");
  }

  return {
    "Content-Type": "application/json",
    "Authorization": "Bearer " + session.token
  };
}

async function agriRegister(name, phone, password, role) {
  const response = await fetch(AUTH_API + "/api/auth/register", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({
      name, phone, password, role, language: "en"
    })
  });

  const data = await response.json();

  if (!response.ok) {
    throw new Error(data.message || "Registration failed");
  }

  if (!data.token || !data.user || data.user.role !== role) {
    throw new Error("Invalid registration response from server.");
  }

  localStorage.setItem("agribridge_session_" + role, JSON.stringify(data));
  return data;
}

async function agriLogin(phone, password, role) {
  const response = await fetch(AUTH_API + "/api/auth/login", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ phone, password })
  });

  const data = await response.json();

  if (!response.ok) {
    throw new Error(data.message || "Login failed");
  }

  if (!data.token || !data.user || data.user.role !== role) {
    throw new Error("This account is not registered as " + role + ".");
  }

  localStorage.setItem("agribridge_session_" + role, JSON.stringify(data));
  return data;
}

function agriLogout(role) {
  const session = getAgriSession(role);

  if (session && session.token) {
    fetch(AUTH_API + "/api/auth/logout", {
      method: "POST",
      headers: { "Authorization": "Bearer " + session.token }
    }).catch(console.error);
  }

  localStorage.removeItem("agribridge_session_" + role);
}

async function setupAgriAuth() {
  const farmerForm = document.getElementById("farmerForm");
  const buyerForm = document.getElementById("buyerForm");

  async function handleAuth(form, role, action) {
    const f = Object.fromEntries(new FormData(form));
    const message = document.getElementById(role + "AuthMessage");

    try {
      const name = role === "farmer" ? f.name : f.buyer;

      if (!f.phone || !f.password ||
          (action === "register" && !name)) {
        throw new Error("Enter name, mobile number and password.");
      }

      if (f.password.length < 8) {
        throw new Error("Password must contain at least 8 characters.");
      }

      message.textContent = "Please wait...";

      if (action === "register") {
        await agriRegister(name, f.phone, f.password, role);
      } else {
        await agriLogin(f.phone, f.password, role);
      }

      message.textContent =
        "Success! You can now submit your " +
        (role === "farmer" ? "crop listing." : "requirement.");
    } catch (error) {
      message.textContent = navigator.onLine ? error.message : "Internet இல்லை. Login பண்ணியிருந்தா கீழே உள்ள submit button அழுத்துங்க.";
    }
  }

  document.getElementById("farmerRegister").addEventListener("click", () =>
    handleAuth(farmerForm, "farmer", "register")
  );

  document.getElementById("farmerLogin").addEventListener("click", () =>
    handleAuth(farmerForm, "farmer", "login")
  );

  document.getElementById("buyerRegister").addEventListener("click", () =>
    handleAuth(buyerForm, "buyer", "register")
  );

  document.getElementById("buyerLogin").addEventListener("click", () =>
    handleAuth(buyerForm, "buyer", "login")
  );
}

window.addEventListener("DOMContentLoaded", setupAgriAuth);
