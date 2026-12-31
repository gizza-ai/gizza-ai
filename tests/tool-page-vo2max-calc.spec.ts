import { test, expect } from './fixtures';

const url = '/tools/vo2max-calc/';
const out = '#tool-output';

// 2,400 m is 42.4: bodynumeral.com, "How to calculate VO2 max". Kaminsky et al. 2022, table 3,
// men aged 40 to 49: 40.9 is the 70th and 45.2 the 80th percentile.
test('vo2max-calc: exact result of the Cooper test', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator(out)).toHaveText('');
  await page.fill('#in-distance', '2400 m');
  await expect(page.locator(out)).toContainText('No percentile: it needs your age and sex.');
  await page.fill('#in-age', '45');
  await page.selectOption('#in-sex', 'male');
  await expect(page.locator(out)).toContainText('men aged 40 to 49');
  expect(await page.locator(out).textContent()).toBe(
    [
      'Estimated VO2 max: 42.4 ml/kg/min (Cooper 12-minute run).',
      'Typical error about ±5: for roughly two of three people a lab test would give 37.4 to 47.4.',
      'Fitness: between the 70th and 80th percentile for men aged 40 to 49. With the typical error: 50th to 90th.',
      'That is 12.1 METs (1 MET = 3.5 ml/kg/min).',
      '',
      'Read as: 2400 m in 12 minutes, age 45, male.',
      'Formula: (distance in m − 504.9) ÷ 44.73',
      '(2400 − 504.9) ÷ 44.73 = 42.4',
      'Source: Cooper 1968, JAMA 203:201-204.',
      'Percentiles: treadmill tests of US adults aged 20 to 89 in the FRIEND registry, Kaminsky et al. 2022, Mayo Clin Proc 97:285-293.',
    ].join('\n'),
  );
});

// University of Michigan, "Predicting Aerobic Power Using the 1-Mile Walk Test": 42.3.
test('vo2max-calc: Rockport deep link', async ({ page }) => {
  const query = new URLSearchParams({ test: 'rockport', time: '13:33.6', heart_rate: '145', weight: '155.5 lb', age: '30', sex: 'female' });
  await page.goto(`${url}?${query}`);
  await expect(page.locator(out)).toContainText('Estimated VO2 max: 42.3 ml/kg/min (Rockport one-mile walk).');
  await expect(page.locator(out)).toContainText('above the 90th percentile for women aged 30 to 39');
  await expect(page.locator('#in-distance')).toBeHidden();
});

test('vo2max-calc: only the fields of the chosen test are shown', async ({ page }) => {
  await page.goto(url);
  const shown = async (names: string[]) => {
    for (const name of ['distance', 'time', 'heart_rate', 'weight']) {
      const visible = names.includes(name);
      await expect(page.locator(`#in-${name}`)).toBeVisible({ visible });
      await expect(page.locator(`label[for="in-${name}"]`)).toBeVisible({ visible });
    }
  };
  await shown(['distance']);
  const top = async (name: string) => (await page.locator(`#in-${name}`).boundingBox())!.y;
  expect(await top('test')).toBeLessThan(await top('distance'));
  await page.fill('#in-distance', '1.5 miles');
  await expect(page.locator(out)).toContainText('VO2 max: 42.7');
  await page.selectOption('#in-test', 'run_1_5_mile');
  await shown(['time']);
  // 13:00 is 40.7: bodynumeral.com.
  await page.fill('#in-time', '13:00');
  await expect(page.locator(out)).toContainText('VO2 max: 40.7');
  // The time of the run is not the time of the walk.
  await page.selectOption('#in-test', 'rockport');
  await shown(['time', 'heart_rate', 'weight']);
  await expect(page.locator('#in-time')).toHaveValue('');
  await page.fill('#in-time', '15:00');
  await expect(page.locator(out)).toContainText('Missing for the Rockport one-mile walk: heart_rate');
  await expect(page.locator(out)).not.toHaveClass(/error/);
  await page.selectOption('#in-test', 'cooper');
  await expect(page.locator('#in-distance')).toHaveValue('1.5 miles');
  await shown(['distance']);
  await expect(page.locator(out)).toContainText('VO2 max: 42.7');
  await expect(page.locator(out)).not.toContainText('Not used');
  await page.click('#tool-reset');
  await expect(page.locator(out)).toHaveText('');
  await shown(['distance']);
});

test('vo2max-calc: the examples for the CLI and the link work', async ({ page }) => {
  await page.goto(url);
  await expect(page.locator('.tool-cli-code').first()).toContainText("gizza tool vo2max-calc 'distance=2400 m'");
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('VO2 max: 42.4');
  // Nothing that was in the link is hidden.
  await expect(page.locator(out)).toContainText('Not used: weight and heart rate');
  await expect(page.locator('#in-weight')).toBeVisible();
});

// Expected values: Python 3 with the published formulas.
test('vo2max-calc: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text, group] of [
    ['Rockport walk, 15:20', 'VO2 max: 29.6', 'women aged 50 to 59'],
    ['1.5 miles in 13:00', 'VO2 max: 40.7', 'women aged 30 to 39'],
    ['Cooper, 2400 m', 'VO2 max: 42.4', 'men aged 40 to 49'],
    ['Rockport walk, 15:20', 'VO2 max: 29.6', 'women aged 50 to 59'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text);
    await expect(page.locator(out)).toContainText(group);
    await expect(page.locator(out)).not.toContainText('Note:');
  }
});

test('vo2max-calc: unclear input is refused or named', async ({ page }) => {
  const result = page.locator(out);
  const check = async (field: string, cases: [string, string][]) => {
    for (const [value, text] of cases) {
      await page.fill(`#in-${field}`, value);
      await expect(result).toContainText(text);
      await expect(result).toHaveClass(/error/);
    }
  };
  await page.goto(url);
  await check('distance', [
    ['1.5', 'Write 1.5 km or 1.5 miles'],
    ['1.5 m', 'Did you mean 1.5 km or 1.5 miles?'],
    ['6 laps', 'that is 2400 m'],
    ['10 km', 'outside the possible 1000 to 4800 m'],
    ['-2400 m', 'negative'],
    ['é', 'not clear'],
    ['9'.repeat(101), 'at most 100 characters'],
  ]);
  await page.fill('#in-distance', '2,400 m');
  await expect(result).toContainText('2,400 m was read as 2400 m');
  await expect(result).not.toHaveClass(/error/);

  await page.selectOption('#in-test', 'run_1_5_mile');
  await check('time', [
    ['12.30', 'could mean 12:18 or 12:30'],
    ['1230', 'could mean 12:30 or 20:30'],
    ['12:5', 'could be 12:05 or 12:50'],
    ['5:00', 'outside the possible 6:00 to 30:00'],
  ]);
  await page.fill('#in-time', '12.5');
  await expect(result).toContainText('12.5 was read as 12:30');

  await page.goto(`${url}?test=rockport&time=15:00&heart_rate=130&weight=70+kg&age=40&sex=female`);
  await expect(result).toContainText('VO2 max: 36.2');
  await check('weight', [['70', 'Write 70 kg or 70 lb'], ['11 st', '1 stone is 14 lb']]);
  await page.fill('#in-weight', '70 kg');
  await check('heart_rate', [['20', '120 if you counted for 10 seconds'], ['230', 'above the possible']]);
  await page.fill('#in-heart_rate', '65');
  await expect(result).toContainText('a resting heart rate');
});

test('vo2max-calc: fits a phone', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 800 });
  try {
    await page.goto(`${url}?distance=2400+m&age=45&sex=male`);
    await expect(page.locator(out)).toContainText('VO2 max: 42.4');
    expect(await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth)).toBeLessThanOrEqual(0);
  } finally {
    await page.setViewportSize({ width: 1280, height: 720 });
  }
});
