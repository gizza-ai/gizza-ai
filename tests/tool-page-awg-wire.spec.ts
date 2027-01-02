import { test, expect } from './fixtures';

const url = '/tools/awg-wire/';
const out = '#tool-output';

// Sizes as in https://www.rapidtables.com/calc/wire/awg-to-mm.html: 2.0525 mm, 3.3088 mm².
// Resistance from 1.7241e-8 Ω·m: 5.2107 Ω/km. 4 ÷ 3.3088 is 20.9% more.
test('awg-wire: exact result for a gauge', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-wire', '12');
  await expect(result).toContainText('AWG 12', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      'AWG 12, copper, 20 °C',
      'Diameter: 2.0525 mm (0.080808 in)',
      'Area: 3.3088 mm² (6.5299 kcmil, 6,529.9 circular mils)',
      'Resistance: 5.2107 Ω/km (1.5882 Ω per 1000 ft)',
      'Nearest metric size: 4 mm² (not equal: 20.9% more area)',
      '',
      'This is not the current that the wire can carry safely (ampacity). That depends on insulation, bundling, ambient temperature and the electrical code, such as NEC table 310.16.',
      'Calculated for one solid, round wire from the ASTM B258 formula and the resistivity at 20 °C. Handbook tables can differ in the last digit, because they round the diameter first.',
    ].join('\n'),
  );
  // Gauge 0000 is 0.46 in by definition, so 460² circular mils.
  await page.fill('#in-wire', '4/0');
  await expect(result).toContainText('Diameter: 11.684 mm (0.46 in)');
  await expect(result).toContainText('211,600 circular mils');
  // NEC chapter 9, table 8: solid aluminium 12 at 75 °C has 3.18 Ω per 1000 ft.
  await page.fill('#in-wire', '12');
  await page.selectOption('#in-metal', 'aluminium');
  await page.fill('#in-temperature', '167 °F');
  await expect(result).toContainText('(3.1807 Ω per 1000 ft)');
});

// Reference script with Python's decimal module: 4.76466 V, 3.97055%, 71.4699 W, 23.0296 m.
test('awg-wire: deep link with a voltage drop', async ({ page }) => {
  const query = new URLSearchParams({ wire: '12', system: 'single-phase', length: '100 ft', current: '15 A', voltage: '120 V' });
  await page.goto(`${url}?${query}`);
  const result = page.locator(out);
  for (const text of [
    'Run: single-phase AC, 30.48 m (100 ft) one way',
    'there and back, 2 × the one-way length',
    'Voltage drop: 4.7647 V, 3.971% of 120 V',
    'Power lost in the wire: 71.47 W',
    'Smallest size within 3%: AWG 10, with a drop of 2.497%',
    'Longest run of AWG 12 within 3%: 23.02 m (75.52 ft) one way',
    'not a safety rating',
  ]) {
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  // √3 instead of 2: 4.7647 × 1.73205 ÷ 2 = 4.1263
  await page.selectOption('#in-system', 'three-phase');
  await expect(result).toContainText('Voltage drop: 4.1263 V');
});

test('awg-wire: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [name, text] of [
    ['2.5 mm² to AWG', 'Calculated gauge number: 13.21'],
    ['Drop: AWG 12, 100 ft, 15 A, 120 V', '3.971% of 120 V'],
    // Reference script: 2.49084% for gauge 7
    ['Find the wire: 12 V, 20 ft, 15 A', 'Smallest size within 3%: AWG 7, with a drop of 2.491%'],
    ['AWG 12', 'AWG 12, copper, 20 °C'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await expect(result).not.toContainText('Voltage drop:');
});

test('awg-wire: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [wire, text] of [
    ['2.5', 'Write 2.5 mm² for an area, 2.5 mm for a diameter'],
    ['2.5 mm', 'was read as the diameter of the bare wire'],
    ['12/2', 'two conductors of gauge 12'],
    ['AWG-3', 'could be gauge 3 or gauge -3'],
    ['-3', 'was read as the gauge 4/0'],
    ['12 SWG', 'not American Wire Gauge'],
    ['250', 'write 250 kcmil'],
    ['é', 'could not be read'],
  ]) {
    await page.fill('#in-wire', wire);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await page.fill('#in-wire', '12');
  await page.fill('#in-length', '30');
  await expect(result).toContainText('Write 30 m or 30 ft');
  await page.fill('#in-length', '30 m');
  await expect(result).toContainText('current is empty');
});

test('awg-wire: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toContainText('gizza tool awg-wire "12"');
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Voltage drop: 4.7647 V, 3.971% of 120 V', { timeout: 15000 });
});
