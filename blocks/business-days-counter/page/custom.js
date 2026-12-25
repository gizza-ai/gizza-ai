// business-days-counter page module. The result itself is shown, copied and saved by the shared
// page code.

export function setup() {
  // The browser's date pickers drop text they cannot show, such as ?start_date=today or
  // ?end_date=5 January 2026 in a link. Show it in a plain field instead.
  const query = new URLSearchParams(location.search);
  for (const name of ["start_date", "end_date"]) {
    const field = document.getElementById(`in-${name}`);
    const text = query.get(name);
    if (field && text && !field.value) {
      field.type = "text";
      field.value = text;
    }
  }
}
