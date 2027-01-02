import { test, expect } from './fixtures';

const url = '/tools/555-timer-calc/';
const out = '#tool-output';

// Wikipedia, "555 timer IC", astable examples: 8.2 kΩ, 68 kΩ and 10 nF give 1 kHz +0.048%, 52.8%.
test('555-timer-calc: frequency from R1, R2 and C', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-c', '10 nF');
  await page.fill('#in-r1', '8.2k');
  await page.fill('#in-r2', '68k');
  await expect(page.locator(out)).toContainText('Frequency: 1.00048 kHz', { timeout: 15000 });
  expect(await page.locator(out).textContent()).toBe(
    [
      'Frequency: 1.00048 kHz',
      'Duty cycle: 52.8433% (time high ÷ period)',
      'Period: 999.518 µs',
      'Time high: 528.178 µs',
      'Time low: 471.34 µs',
      '',
      'Circuit: astable, R1 = 8.2 kΩ, R2 = 68 kΩ, C = 10 nF (0.01 µF)',
      'Calculation: f = 1 ÷ (ln 2 × (R1 + 2 × R2) × C) = 1 ÷ (0.693147 × (8.2 kΩ + 2 × 68 kΩ) × 10 nF) = 1.00048 kHz',
      'Datasheet constant: 998.613 Hz with the rounded 1.44 of the datasheets (0.19% lower)',
    ].join('\n'),
  );
});

// Wikipedia, same article, monostable examples: 91 kΩ and 10 µF give 1 s −0.026%.
test('555-timer-calc: monostable, both directions', async ({ page }) => {
  await page.goto(url);
  await page.selectOption('#in-mode', 'monostable');
  for (const hidden of ['r2', 'frequency', 'duty']) {
    await expect(page.locator(`#in-${hidden}`)).toBeHidden();
    await expect(page.locator(`label[for="in-${hidden}"]`)).toBeHidden();
  }
  await page.fill('#in-c', '10 µF');
  await page.fill('#in-r1', '91k');
  await expect(page.locator(out)).toContainText('Pulse width: 999.737 ms', { timeout: 15000 });
  await page.fill('#in-r1', '');
  await page.fill('#in-pulse_width', '1 s');
  await expect(page.locator(out)).toContainText('Nearest E24 values: R1 = 91 kΩ', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('Pulse width compared with wanted: -0.03%');
});

// By hand: 1 ÷ (1000 × ln 2 × 1e-8) = 144269.5 Ω; R1 = 20% of it, R2 = 40%. Nearest E12: 27k and
// 56k, which give 1 ÷ (ln 2 × 139000 × 1e-8) = 1037.91 Hz and 83 ÷ 139 = 59.7122%.
test('555-timer-calc: resistors from a link', async ({ page }) => {
  const query = new URLSearchParams({ c: '10n', frequency: '1 kHz', duty: '60%', e_series: 'E12', r_tolerance: '5%', c_tolerance: '10%' });
  await page.goto(`${url}?${query}`);
  const result = page.locator(out);
  await expect(result).toContainText('Calculated: R1 = 28.8539 kΩ, R2 = 57.7078 kΩ', { timeout: 15000 });
  await expect(result).toContainText('Nearest E12 values: R1 = 27 kΩ, R2 = 56 kΩ');
  await expect(result).toContainText('Frequency: 1.03791 kHz');
  await expect(result).toContainText('Duty cycle: 59.7122%');
  await expect(result).toContainText('Frequency compared with wanted: +3.79%');
  // 1037.91 ÷ 1.155 and ÷ 0.855
  await expect(result).toContainText('frequency 898.623 Hz to 1.21393 kHz');
});

// The link that the page itself prints: unused fields say "none".
test('555-timer-calc: printed link works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('code', { hasText: '?c=' }).first().textContent())!.trim();
  await page.goto(url + link.slice(link.indexOf('?')));
  await expect(page.locator(out)).toContainText('Circuit: astable, R1 = 10 kΩ, R2 = 68 kΩ, C = 100 nF', { timeout: 15000 });
  await expect(page.locator('#in-pulse_width')).toBeHidden();
});

test('555-timer-calc: 50% needs the diode', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-c', '10n');
  await page.fill('#in-frequency', '1 kHz');
  await page.fill('#in-duty', '50%');
  await expect(page.locator(out)).toContainText('always above 50%', { timeout: 15000 });
  await page.selectOption('#in-mode', 'astable_diode');
  await expect(page.locator(out)).toContainText('Calculated: R1 = 72.1348 kΩ, R2 = 72.1348 kΩ', { timeout: 15000 });
  await expect(page.locator(out)).toContainText('approximate');
});

test('555-timer-calc: two readings are named or refused', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-r1', '10k');
  await page.fill('#in-r2', '10k');
  for (const [c, text] of [
    ['10 mF', 'write 10uF'],
    ['104', 'means 100 nF: write 100nF'],
    ['1,500 pF', 'C = 1.5 nF (0.0015 µF)'],
    ['100n ±10%', 'Capacitor tolerance'],
  ]) {
    await page.fill('#in-c', c);
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
  await page.fill('#in-c', '100n');
  await page.fill('#in-frequency', '1 kHz');
  await expect(page.locator(out)).toContainText('Enter either R1 and R2', { timeout: 15000 });
});

test('555-timer-calc: examples replace each other', async ({ page }) => {
  await page.goto(url);
  await page.getByRole('button', { name: 'Resistor for a 10 s pulse' }).click();
  await expect(page.locator(out)).toContainText('Nearest E24 values: R1 = 91 kΩ', { timeout: 15000 });
  await page.getByRole('button', { name: '1 kHz oscillator' }).click();
  await expect(page.locator(out)).toContainText('Frequency: 1.00048 kHz', { timeout: 15000 });
  await expect(page.locator('#in-pulse_width')).toBeHidden();
});
