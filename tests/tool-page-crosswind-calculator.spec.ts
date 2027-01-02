import { test, expect } from './fixtures';

const url = '/tools/crosswind-calculator/';
const out = '#tool-output';
const late = { timeout: 15000 };

// 20 × sin 30° = 10.0 and 20 × cos 30° = 17.3; for 30 kt: 15.0 and 26.0
test('crosswind-calculator: exact result, and what is missing is asked for', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-wind', '300 at 20 kt gusting 30');
  await expect(result).toContainText('Enter the runway', late);
  await expect(result).not.toHaveClass(/error/);
  await page.fill('#in-runway', '27');
  await expect(result).toContainText('Runway 27: crosswind 10.0 kt', late);
  expect(await result.textContent()).toBe(
    [
      'Runway 27: crosswind 10.0 kt from the right, headwind 17.3 kt',
      'In gusts: crosswind 15.0 kt from the right, headwind 26.0 kt',
      '',
      'Wind: from 300° at 20 kt, gusting 30 kt',
      'Runway heading: 270°',
      'Angle between wind and runway: 30°',
      '',
      'Directions are used as entered, without a correction for magnetic variation. Runway numbers are magnetic. The wind in a METAR or TAF is true, and the wind from a tower or ATIS is magnetic.',
    ].join('\n'),
  );
});

// 12 × sin 190° = -2.1, 12 × cos 190° = -11.8
test('crosswind-calculator: deep link, tailwind from the left', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ wind: '28012KT', runway: '9' })}`);
  await expect(page.locator(out)).toContainText('Runway 09: crosswind 2.1 kt from the left, tailwind 11.8 kt', late);
});

test('crosswind-calculator: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['Runway 27, wind 300 at 20', 'Runway 27: crosswind 10.0 kt from the right, headwind 17.3 kt'],
    // 27 × sin 30° = 13.5, 27 × cos 30° = 23.4
    ['With gusts, from a METAR', 'In gusts: crosswind 13.5 kt from the left, headwind 23.4 kt'],
    // 25 × cos 40° = 19.2
    ['Compare two runways', 'Most headwind: runway 36, 19.2 km/h'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, late);
  }
});

test('crosswind-calculator: errors say what to change', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-wind', '300 at 20');
  await page.fill('#in-runway', '270');
  await expect(result).toContainText('write 270 in the heading field (0 to 360)', late);
  await expect(result).toHaveClass(/error/);
  await page.fill('#in-runway', '');
  await page.fill('#in-heading', '270');
  await expect(result).toContainText('Heading 270°: crosswind 10.0 kt from the right, headwind 17.3 kt', late);
  await page.fill('#in-wind', '20 at 300');
  await expect(result).toContainText('The direction comes first', late);
  await page.fill('#in-wind', 'VRB05KT');
  await expect(result).toContainText('crosswind up to 5 kt from either side', late);
});
