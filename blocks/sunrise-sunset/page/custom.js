// sunrise-sunset page module: coordinates pasted as a pair, and the position of the device.
// The result is shown, copied and saved by the shared page code.

const field = (name) => document.getElementById(`in-${name}`);

function fill(name, value) {
  const el = field(name);
  el.value = value;
  el.dispatchEvent(new Event("input", { bubbles: true }));
  el.dispatchEvent(new Event("change", { bubbles: true }));
}

// Maps copy "51.5074, -0.1278". Only a clear pair in that order: each number has its own
// decimal dot and the first can be a latitude.
function pair(text) {
  const match = /^\s*\(?\s*([-+]?\d{1,2}\.\d+)\s*(?:,\s*|\s+)([-+]?\d{1,3}\.\d+)\s*\)?\s*$/.exec(text);
  return match ? [match[1], match[2]] : null;
}

export function setup() {
  // The browser's date picker drops text it cannot show, such as ?date=today in a link. Show
  // it in a plain field instead.
  const text = new URLSearchParams(location.search).get("date");
  const date = field("date");
  if (date && text && !date.value) {
    date.type = "text";
    date.value = text;
  }

  for (const name of ["latitude", "longitude"]) {
    field(name).addEventListener("paste", (event) => {
      const found = pair(event.clipboardData?.getData("text") ?? "");
      if (!found) return;
      event.preventDefault();
      fill("latitude", found[0]);
      fill("longitude", found[1]);
    });
  }

  if (!navigator.geolocation) return;
  const row = document.createElement("div");
  row.className = "sun-locate";
  const button = document.createElement("button");
  button.type = "button";
  button.textContent = "Use my location";
  const status = document.createElement("span");
  status.setAttribute("role", "status");
  row.append(button, status);
  (document.querySelector('label[for="in-latitude"]') ?? field("latitude")).before(row);
  button.addEventListener("click", () => {
    button.disabled = true;
    status.textContent = "Waiting for your browser…";
    navigator.geolocation.getCurrentPosition(
      ({ coords }) => {
        button.disabled = false;
        status.textContent = "";
        // Three decimals are about 100 m, less than a second of sunrise.
        fill("latitude", coords.latitude.toFixed(3));
        fill("longitude", coords.longitude.toFixed(3));
      },
      () => {
        button.disabled = false;
        status.textContent = "Your browser did not give a location. Enter the coordinates instead.";
      },
      { timeout: 20000, maximumAge: 600000 },
    );
  });
}
