// grade-calc page module: shows the list of categories after the fields for the final exam.
// It is the first input in meta.toml, because the CLI example on the page uses the first one.
export function setup() {
  const list = document.getElementById("in-categories");
  const label = document.querySelector('label[for="in-categories"]');
  // Moving a field drops its focus, and with it what someone types while the page loads.
  const typing = document.activeElement === list;
  document.getElementById("in-final_points").after(label, list);
  if (typing) list.focus({ preventScroll: true });
}
