import { test, expect } from './fixtures';

const url = '/tools/capacitor-code-decoder/';
const out = '#tool-output';
const field = '#in-marking';

// Murata, part numbering: 2A is 100 V. Three-digit table of cs.umb.edu: 104 is 100000 pF, 0.1 µF.
test('capacitor-code-decoder: exact result for a code', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill(field, '2A104J');
  await expect(result).toContainText('2A104J = 100 nF', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      '2A104J = 100 nF',
      '100,000 pF = 100 nF = 0.1 µF = 1 × 10⁻⁷ F',
      'Tolerance: ±5%, so 95 nF to 105 nF',
      'Rated voltage: 100 V DC (code 2A)',
      '',
      'How it was read',
      '2A: rated voltage 100 V DC (Murata, chip MLCC part numbering)',
      '10: the first two digits',
      '4: multiplier 10,000 (4 zeros): 10 × 10,000 = 100,000 pF',
      'J: tolerance ±5%',
      '',
      'Codes for 100 nF',
      'Three digits: 104J',
      'With a letter: 100nJ or µ1J',
      'SMD, two characters (EIA-198): A5',
      '',
      'Notes',
      '2A is the code of Murata and others. Panasonic uses 2A in the part numbers of its ECQE film capacitors for 250 V AC.',
    ].join('\n'),
  );
});

// KEMET ordering information: 2.2 pF is 229, 0.50 pF is 508. Vishay 45028: S4 is 47 000 pF.
test('capacitor-code-decoder: other codes and values', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [marking, text] of [
    ['229', '229 = 2.2 pF'],
    ['508', '508 = 0.5 pF'],
    ['4R7C', 'Tolerance: ±0.25 pF, so 4.45 pF to 4.95 pF'],
    ['n47', 'n47 = 470 pF'],
    ['S4', 'S4 = 47 nF'],
    ['104K 50V', 'Rated voltage: 50 V'],
    ['4.7 nF', '4.7 nF = code 472'],
    ['4.99 nF', 'Nearest standard values (E24): 4.7 nF (472) and 5.1 nF (512)'],
    // stompboxlayout.com: 1K63 is 1 µF ±10% 63V. KEMET: KA8 is 100 µF. IEC 60062: F is ±1 pF below 10 pF.
    ['1K63', '1K63 = 1 µF'],
    ['1J63', '1 pF: the number in picofarads'],
    ['KA8', 'KA8 = 100 µF'],
    ['4R7F', 'read as the tolerance ±1 pF, not as farad'],
    ['104; 223J', '223J = 22 nF'],
  ]) {
    await page.fill(field, marking);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

test('capacitor-code-decoder: two readings are named or refused', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [marking, text] of [
    ['100', '100 µF: the number printed in full in µF'],
    ['104 pF', '100 nF: the three-digit code 104'],
    ['4.7', '4.7 pF: picofarads'],
    ['1000', 'Write it with its unit, such as 1000 pF'],
    ['R5', 'Write R50 or 430 nF'],
    ['104,223', 'Separate capacitors with a semicolon'],
    ['10K63', 'Write 10 µF K 63V or 10 pF K 63V'],
    ['100F 2.7V', 'Write 100 farad, or 10 pF F'],
    ['9Z104', '9Z, which is not a voltage code'],
    ['104 ±999%', '±999% is not a possible tolerance'],
    ['104 999999V', 'not a likely rated voltage'],
    ['4K7', 'looks like a resistor marking'],
    ['<b>é</b>', 'is not a capacitor marking'],
  ]) {
    await page.fill(field, marking);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

test('capacitor-code-decoder: link and example chips', async ({ page }) => {
  await page.goto(`${url}?marking=472J`);
  const result = page.locator(out);
  await expect(result).toContainText('Tolerance: ±5%, so 4.465 nF to 4.935 nF', { timeout: 15000 });
  for (const [name, text] of [
    ['2A104J', '2A104J = 100 nF'],
    ['Code for 4.7 nF', '4.7 nF = code 472'],
    ['104', '104 = 100 nF'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
  }
});

test('capacitor-code-decoder: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toContainText('2A104J');
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('2A104J = 100 nF', { timeout: 15000 });
});
