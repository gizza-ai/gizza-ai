// stair-calculator page module.

export function setup() {
  // A number field reads "1,5" or "15 steps" as empty, and the count would be silently ignored.
  const risers = document.getElementById("in-risers");
  risers.type = "text";
  risers.inputMode = "numeric";
}
