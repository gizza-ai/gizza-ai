// mann-whitney-test page module.
export function setup() {
  // A number field reads "0,1" as empty, and the test would use 0.05 without a word.
  const alpha = document.getElementById("in-alpha");
  alpha.type = "text";
  alpha.inputMode = "decimal";
  document.getElementById("in-data2").placeholder = "such as 20, 11, 17, 12";
}
