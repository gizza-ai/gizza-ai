// sleep-cycle-calc page module.
const OTHER = { "in-wake_time": "in-bedtime", "in-bedtime": "in-wake_time" };

// Only one of the two times is used. This runs in the capture phase, before the shared
// driver reads the fields.
document.addEventListener("input", (event) => {
  const other = document.getElementById(OTHER[event.target?.id] ?? "");
  if (other && event.target.value.trim()) other.value = "";
}, true);

export function setup() {
  const bedtime = document.getElementById("in-bedtime");
  if (!bedtime || document.getElementById("sleep-now")) return;
  // The generated example link fills in both times, which is an error.
  for (const code of document.querySelectorAll(".tool-cli-code code")) {
    if (code.textContent.includes("&bedtime=")) code.textContent = code.textContent.replace(/&bedtime=[^&]*/, "");
  }
  // The calculation has no clock, so the page gives it the time of this device.
  const button = Object.assign(document.createElement("button"), { id: "sleep-now", type: "button", className: "sleep-now", textContent: "Use the current time" });
  button.addEventListener("click", () => {
    const now = new Date();
    const [hour, minute] = [now.getHours(), now.getMinutes()];
    // With AM or PM: "10:05" alone is read as the evening, and "12:30" is refused.
    bedtime.value = `${hour % 12 || 12}:${String(minute).padStart(2, "0")} ${hour < 12 ? "AM" : "PM"}`;
    bedtime.dispatchEvent(new Event("input", { bubbles: true }));
  });
  bedtime.after(button);
}

// The first line of the result is the answer and stands out.
export function renderResult(_text, { out }) {
  // After the shared driver has set the text, so that Copy and Download keep working.
  queueMicrotask(() => {
    const text = out.textContent;
    const end = text.indexOf("\n");
    if (end < 0) return;
    const answer = Object.assign(document.createElement("span"), { className: "sleep-answer", textContent: text.slice(0, end) });
    out.replaceChildren(answer, text.slice(end));
  });
  return false;
}
