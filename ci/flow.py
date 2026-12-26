# CI: farmer -> buyer -> match -> accept -> phone number privacy
import json, urllib.request, urllib.error
from datetime import date, timedelta

B = "http://127.0.0.1:3000/api"

def call(want, method, path, body=None, token=None):
    headers = {"content-type": "application/json"}
    if token:
        headers["authorization"] = "Bearer " + token
    data = json.dumps(body).encode() if body else None
    req = urllib.request.Request(B + path, data=data, headers=headers, method=method)
    try:
        with urllib.request.urlopen(req) as res:
            status, out = res.status, json.load(res)
    except urllib.error.HTTPError as err:
        status, out = err.code, json.load(err)
    assert status == want, f"{method} {path}: expected {want}, got {status} {out}"
    print("ok", method, path.split("?")[0], status)
    return out

def user(name, phone, role):
    body = {"name": name, "phone": phone, "password": "testpass123", "role": role}
    return call(201, "POST", "/auth/register", body)["token"]

farmer = user("F", "9000000011", "farmer")
buyer = user("B", "9000000012", "buyer")
other = user("X", "9000000013", "buyer")
soon = lambda days: (date.today() + timedelta(days=days)).isoformat()

listing = call(201, "POST", "/listings", {"commodity": "Tomato", "quantity_kg": 100,
    "village": "V", "harvest_date": soon(2), "asking_price": 25, "variety": "Country", "grade": "A", "lat": 11.664, "lon": 78.146}, farmer)["id"]
demand = call(201, "POST", "/demands", {"commodity": "Tomato", "qty_min_kg": 50,
    "qty_max_kg": 150, "needed_by": soon(4), "offer_price": 27,
    "needed_from": soon(0), "radius_km": 20, "lat": 11.70, "lon": 78.15}, buyer)["id"]
# thoorathil irukkura buyer-ku (5 km radius) match aaga koodadhu
far = call(201, "POST", "/demands", {"commodity": "Tomato", "qty_min_kg": 50, "qty_max_kg": 150,
    "needed_by": soon(4), "radius_km": 5, "lat": 11.341, "lon": 77.717}, other)["id"]
assert call(200, "GET", "/matches/demand?demand_id=" + far, token=other)["count"] == 0

assert call(200, "GET", "/matches/listing?listing_id=" + listing, token=farmer)["count"] == 1
assert call(200, "GET", "/matches/demand?demand_id=" + demand, token=buyer)["count"] == 1

m = call(200, "GET", "/matches/demand?demand_id=" + demand, token=buyer)["matches"][0]
assert (m["variety"], m["grade"]) == ("Country", "A"), m

interest = call(201, "POST", "/interests", {"listing_id": listing, "demand_id": demand}, buyer)["id"]
q = "?interest_id=" + interest

call(403, "GET", "/interests/contact" + q, token=buyer)
call(403, "GET", "/interests/contact" + q, token=farmer)
assert call(200, "POST", "/interests/accept" + q, token=buyer)["status"] == "pending"
assert call(200, "POST", "/interests/accept" + q, token=farmer)["status"] == "accepted"
assert call(200, "GET", "/interests/contact" + q, token=buyer)["phone"] == "9000000011"
assert call(200, "GET", "/interests/contact" + q, token=farmer)["phone"] == "9000000012"
call(403, "GET", "/interests/contact" + q, token=other)
call(401, "GET", "/interests/contact" + q)
print("FLOW OK")
