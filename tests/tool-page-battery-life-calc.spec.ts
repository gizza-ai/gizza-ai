import { test, expect } from './fixtures';

const url = '/tools/battery-life-calc/';
const out = '#tool-output';
const late = { timeout: 15000 };

// By hand: 100 Ah × 12 V × 50% × 85% ÷ 60 W = 510 Wh ÷ 60 W = 8.5 h
test('battery-life-calc: exact result, and the voltage is asked for', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-usable')).toHaveValue('100%');
  await expect(page.locator('#in-efficiency')).toHaveValue('100%');
  await page.fill('#in-capacity', '100 Ah');
  await page.fill('#in-load', '60 W');
  await expect(result).toContainText('so the battery voltage is needed', late);
  await expect(result).not.toHaveClass(/error/);
  await page.fill('#in-voltage', '12 V');
  await expect(result).toContainText('Runtime: 20 h', late);
  await page.fill('#in-usable', '50%');
  await page.fill('#in-efficiency', '85%');
  await expect(result).toContainText('Runtime: 8.5 h', late);
  expect(await result.textContent()).toBe(
    [
      'Runtime: 8.5 h (8 h 30 min)',
      '',
      'Capacity: 100 Ah at 12 V = 1,200 Wh',
      'Usable share: 50%',
      'Efficiency: 85%',
      'Load: 60 W',
      '',
      'Calculation: 1,200 Wh × 50% × 85% ÷ 60 W = 8.5 h',
      '',
      'This is an estimate. The real runtime is shorter at high currents, in the cold and with an old battery.',
    ].join('\n'),
  );
});

// 225 mAh ÷ 0.02 mA = 11,250 h
test('battery-life-calc: deep link', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ capacity: '225 mAh', load: '20 uA' })}`);
  await expect(page.locator(out)).toContainText('Runtime: 11,250 h (468.75 days, 1.28 years)', late);
});

test('battery-life-calc: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['2000 mAh at 50 mA', 'Runtime: 40 h (1.67 days)'],
    ['12 V battery with an inverter', 'Runtime: 8.5 h (8 h 30 min)'],
    // 1600 mAh ÷ 0.8099 mA = 1975.55 h
    ['Sensor that sleeps', 'Runtime: 1,975.55 h (82.31 days)'],
    ['Capacity for 24 hours', 'Capacity needed: 1,500 mAh (1.5 Ah)'],
    ['Power bank: mAh to Wh', 'Converted: 10,000 mAh at 3.7 V = 37 Wh'],
    ['2000 mAh at 50 mA', 'Runtime: 40 h (1.67 days)'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, late);
  }
});

test('battery-life-calc: average of an active and a sleep load', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-load', '80 mA');
  await page.fill('#in-sleep_load', '10 µA');
  await page.fill('#in-active_share', '1%');
  // (80 × 1 + 0.01 × 99) ÷ 100
  await expect(page.locator(out)).toContainText('Average load: 0.8099 mA', late);
});

test('battery-life-calc: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-capacity', '2000 mAh');
  for (const [load, text] of [
    ['5V 2A', 'write 10 W'],
    ['50', 'has no unit'],
    ['50-100 mA', 'not a range'],
    ['50 MW', 'means mega'],
    ['-5 mA', 'cannot be negative'],
    ['9'.repeat(101), 'longer than 100 characters'],
  ]) {
    await page.fill('#in-load', load);
    await expect(result).toContainText(text, late);
    await expect(result).toHaveClass(/error/);
  }
  await page.fill('#in-load', '50 MA');
  await expect(result).toContainText('"MA" was read as mA', late);
  await page.fill('#in-load', '50 mA');
  for (const [capacity, text] of [
    ['10,000 mAh', 'was read as 10000'],
    ['10.000 mAh', 'If you mean 10000'],
    ['2000,000 mAh', 'unusual place'],
  ]) {
    await page.fill('#in-capacity', capacity);
    await expect(result).toContainText(text, late);
  }
});

// In capitals, mAh would read MAH.
test('battery-life-calc: labels keep the case of the units', async ({ page }) => {
  await page.goto(url);
  for (const name of ['capacity', 'load', 'voltage', 'runtime', 'usable', 'efficiency', 'sleep_load', 'active_share']) {
    await expect(page.locator(`label[for="in-${name}"]`)).toHaveCSS('text-transform', 'none');
  }
});

test('battery-life-calc: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toContainText('gizza tool battery-life-calc');
  await expect(page.locator('.tool-cli-code').first()).toContainText("'load=50 mA'");
  const link = ((await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '').trim();
  await page.goto(link.slice(link.indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Runtime: 40 h (1.67 days)', late);
});
