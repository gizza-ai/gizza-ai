import { test, expect } from './fixtures';

const url = '/tools/tire-size-compare/';
const out = '#tool-output';

// ajdesigner.com/tire-size: 24.972 in, 25.402 in, 1.72%, 61.0 mph at an indicated 60 mph.
test('tire-size-compare: exact result, field by field', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(page.locator('#in-speed')).toHaveValue('60');
  await expect(page.locator('#in-speed_unit')).toHaveValue('mph');
  await page.fill('#in-original_size', '225/45R17');
  await page.fill('#in-new_size', '235/40R18');
  await expect(result).toContainText('Odometer', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    [
      '235/40R18 is 1.72% larger in diameter than 225/45R17: at 60 mph on the speedometer you really drive 61 mph.',
      'To really drive 60 mph, the speedometer must show 59 mph.',
      '',
      'Original: 225/45R17 (225 mm wide, sidewall 45% of the width, 17 in rim)',
      'New: 235/40R18 (235 mm wide, sidewall 40% of the width, 18 in rim)',
      '',
      '                      Original      New   Change        %',
      'Diameter, in             24.97    25.40    +0.43     +1.7',
      'Diameter, mm             634.3    645.2    +10.9     +1.7',
      'Circumference, in        78.45    79.80    +1.35     +1.7',
      'Circumference, mm         1993     2027      +34     +1.7',
      'Sidewall, in              3.99     3.70    -0.29     -7.2',
      'Sidewall, mm             101.3     94.0     -7.3     -7.2',
      'Width, in                 8.86     9.25    +0.39     +4.4',
      'Width, mm                  225      235      +10     +4.4',
      'Revolutions per mile       808      794      -14     -1.7',
      'Revolutions per km         502      493       -9     -1.7',
      '',
      'Speedometer, mph         20    30    40    50    60    70    80',
      'True speed, mph        20.3  30.5  40.7  50.9  61.0  71.2  81.4',
      '',
      '- Speedometer error: -1.69% (shown speed compared with true speed)',
      '- Odometer: 100 miles shown are 101.72 miles driven',
      '- Ground clearance: +0.21 in (+5.5 mm)',
      '- The rim diameter is different, so the new tire needs other wheels.',
      '- Revolutions are calculated from the diameter without load. Figures from tire makers are for a loaded tire that flattens at the bottom, usually about 3% higher.',
      '- Assumes that the speedometer is exact with the original tires. Most show a little more than the true speed.',
    ].join('\n'),
  );
  await expect(page.locator('.tire-table')).toHaveCount(2);
  await expect(page.getByRole('link', { name: 'Download' })).toBeVisible();
  await page.selectOption('#in-speed_unit', 'km/h');
  await expect(result).toContainText('at 60 km/h on the speedometer');
  await expect(result).toContainText('Speedometer, km/h        30    50    70    80   100   120   130', { useInnerText: true });
});

// omnicalculator.com/everyday-life/tire-size: 12.3%, 30 mph is really about 33.7 mph.
test('tire-size-compare: deep link', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ original_size: '195/65R15', new_size: '195/85R15', speed: '30', speed_unit: 'mph' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('at 30 mph on the speedometer you really drive 33.7 mph', { timeout: 15000 });
  await expect(result).toContainText('more than 3%');
});

// Diameters of the last three: Council Directive 92/23/EEC, Annex II, Appendix 5.
test('tire-size-compare: every form of size', async ({ page }) => {
  await page.goto(`${url}?original_size=205/55R16`);
  const result = page.locator(out);
  for (const [size, mm] of [
    ['P225/45ZR17 94W', '634.3'],
    ['225 45 17', '634.3'],
    ['LT265/70R17/E', '802.8'],
    ['31x10.50R15LT', '787.4'],
    ['245/680R19', '680.0'],
    ['190/65HR390', '637.0'],
    ['803 mm', '803.0'],
    ['185R14C', '650.0'],
    ['7.50R16LT', '808.0'],
    ['11R22.5', '1050.0'],
  ]) {
    await page.fill('#in-new_size', size);
    await expect(result).toContainText(new RegExp(`Diameter, mm +631\\.9 +${mm.replace('.', '\\.')} `), { timeout: 15000 });
  }
});

test('tire-size-compare: two readings are refused or named', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ original_size: '225/45R17', new_size: '31x1050R15' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('1050 was read as 10.50 inches wide', { timeout: 15000 });
  for (const [field, value, message] of [
    ['new_size', '20 in', 'could be the rim or the overall diameter'],
    ['new_size', '45/225R17', 'Write 225/45R17'],
    ['new_size', '195R17', 'such as 195/80R17'],
    ['original_size', '225/45R17 235/40R18', 'Enter one tire size'],
    ['original_size', '225/45', 'the rim diameter is missing'],
    ['speed', '1,000', 'A comma is read as a decimal comma'],
    ['speed', '501', 'from 1 to 500'],
  ]) {
    const input = page.locator(`#in-${field}`);
    const before = await input.inputValue();
    await input.fill(value);
    await expect(result).toContainText(message);
    await expect(result).toHaveClass(/error/);
    await input.fill(before);
    await expect(result).toContainText('31x10.50R15 is');
    await expect(result).not.toHaveClass(/error/);
  }
  await page.fill('#in-speed', '500');
  await expect(result).toContainText('at 500 mph');
});

test('tire-size-compare: example chips', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['One inch larger wheels', '235/40R18 is 1.72% larger'],
    ['Truck: metric to 33 inch', '33x12.50R17LT is 4.41% larger'],
    ['Smaller winter tires, km/h', 'lower load index (91 instead of 92)'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
});
