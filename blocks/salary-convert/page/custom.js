// A number field drops a typed comma without a word, so 12,50 became 1250. Text
// fields pass it on, and the tool reads it or explains what is unclear.
// This runs on import because the values from a link are filled in before setup().
for (const name of ["amount", "hours_per_week", "days_per_week", "weeks_per_year"]) {
  const field = document.getElementById(`in-${name}`);
  if (field) {
    field.type = "text";
    field.inputMode = "decimal";
  }
}
