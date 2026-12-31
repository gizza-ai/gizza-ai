import { test, expect } from './fixtures';

const url = '/tools/primer-melting-temp/';
const out = '#tool-output';

// OpenWetWare, "Primer Tm estimation methods": 52.4 (SantaLucia '98) and 60 (2 × AT + 4 × GC).
// The other values were calculated with Biopython 1.89 (Bio.SeqUtils.MeltingTemp).
test('primer-melting-temp: exact result', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-sequence', 'TTGCTGACAGGATGCAGAAG');
  await expect(page.locator(out)).toContainText('Tm, nearest neighbor: 52.4 °C', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'Tm, nearest neighbor: 52.4 °C (best estimate)',
      'Tm, GC formula: 46.7 °C (rough)',
      'Tm, Wallace rule: 60 °C (rough)',
      '',
      "Primer: 5'-TTGCTGACAGGATGCAGAAG-3'",
      'Length: 20 bases',
      'GC content: 50%',
      'Conditions: 50 nM primer, 50 mM Na+',
      '',
      'Checks passed:',
      '- Length: 20 bases, within the usual 18 to 30 for a PCR primer.',
      '- GC content: 50%, within the usual 40 to 60%.',
      "- Self-complementary stretch: at most 4 bases in a row, less than the 6 (or 4 at the 3' end) that get a warning.",
      '',
      'Methods:',
      '- Nearest neighbor: SantaLucia 1998 table and salt correction, primer concentration counted as C ÷ 4.',
      '- With C instead of C ÷ 4, for a primer in large excess over its target: 54.3 °C.',
      '- Tm = 1000 × ΔH ÷ (ΔS + 0.368 × 19 × ln[Na+] + 1.987 × ln(C ÷ 4)) − 273.15, with ΔH = −154.9 kcal/mol, ΔS = −418.7 cal/(mol·K), [Na+] = 0.05 M, C = 50 × 10^-9 M.',
      '- GC formula: 81.5 + 0.41 × %GC − 675 ÷ length + 16.6 × log10[Na+].',
      '- Wallace rule: 2 °C × (A+T) + 4 °C × (G+C), without salt or concentration.',
    ].join('\n'),
  );
});

test('primer-melting-temp: deep link', async ({ page }) => {
  const query = new URLSearchParams({ sequence: 'GTAAAACGACGGCCAGT', primer_nanomolar: '250', magnesium_millimolar: '1.5', dntp_millimolar: '0.8' });
  await page.goto(`${url}?${query}`);
  await expect(page.locator(out)).toContainText('Tm, nearest neighbor: 56.9 °C', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Tm, GC formula: 49.8 °C');
  await expect(page.locator(out)).toContainText('together like 150.4 mM Na+');
});

test('primer-melting-temp: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toContainText('gizza tool primer-melting-temp "TTGCTGACAGGATGCAGAAG"');
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Tm, nearest neighbor: 52.4 °C', { timeout: 15000 });
});

test('primer-melting-temp: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text, second] of [
    ['In a PCR buffer with Mg2+', 'Tm, nearest neighbor: 60 °C', 'all four dNTPs together'],
    ['Degenerate primer (27F)', 'Tm, nearest neighbor: 49.4 to 51.1 °C', 'M = A/C'],
    ['Self-complementary', 'Tm, nearest neighbor: 43.8 °C', 'its own reverse complement'],
    ['20-base primer', 'Tm, nearest neighbor: 52.4 °C', 'GC content: 50%'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
    await expect(page.locator(out)).toContainText(second);
  }
});

test('primer-melting-temp: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  for (const [sequence, text] of [
    ['GTAAAACGACGGCCAGT\nCAGGAAACAGCTATGAC', 'could be one primer or several'],
    ["3'-TGACCGGCAGCAAAATG-5'", 'It was turned around'],
    ['GUAAAACGACGGCCAGU', 'write T instead of U'],
    ['gaattcGTAAAACGACGGCCAGT', 'enter only the part that binds'],
    ['Fwd: GTAAAACGACGGCCAGT', 'without a name or label'],
    ['GTAAAAC', 'needs at least 8'],
    ['ACGT'.repeat(16), 'the limit is 60'],
    ['é😀', 'U+00E9'],
  ]) {
    await page.fill('#in-sequence', sequence);
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
  await page.fill('#in-sequence', 'GTAAAACGACGGCCAGT');
  await page.fill('#in-primer_nanomolar', '0.25');
  await expect(page.locator(out)).toContainText('Primer concentration must be from 1 to 100000 nM (nanomolar). If you meant 0.25 µM, enter 250.', { timeout: 15000 });
  await expect(page.locator(out)).toHaveClass(/error/);
  await page.fill('#in-primer_nanomolar', '');
  await expect(page.locator(out)).toContainText('Tm, nearest neighbor: 49.2 °C', { timeout: 15000 });
});

// In capitals, mM would read MM.
test('primer-melting-temp: labels keep the case of the units', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('label[for="in-sodium_millimolar"]')).toHaveCSS('text-transform', 'none');
});
