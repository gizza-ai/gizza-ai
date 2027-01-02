import { test, expect } from './fixtures';

const url = '/tools/kinematics-solver/';
const out = '#tool-output';
const late = { timeout: 15000 };

// v = 9.81 × 3 = 29.43 and s = ½ × 9.81 × 3² = 44.145
test('kinematics-solver: exact result, and what is missing is asked for', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-initial_velocity', '0');
  await page.fill('#in-acceleration', '9.81');
  await expect(result).toContainText('2 so far, so 1 more', late);
  await expect(result).not.toHaveClass(/error/);
  await page.fill('#in-time', '3 s');
  await expect(result).toContainText('Displacement s = 44.145 m', late);
  expect(await result.textContent()).toBe(
    [
      'Displacement s = 44.145 m',
      'Final velocity v = 29.43 m/s',
      '',
      'Given: u = 0 m/s, a = 9.81 m/s², t = 3 s',
      '',
      'Equations',
      'v = u + at = 0 + 9.81 × 3 = 29.43 m/s',
      's = ut + ½at² = 0 × 3 + ½ × 9.81 × 3² = 44.145 m',
      '',
      'Notes',
      'Numbers without a unit were read in SI units: a = 9.81 m/s².',
    ].join('\n'),
  );
});

// (0 − 20) ÷ −5 = 4 and 20² ÷ 10 = 40
test('kinematics-solver: deep link, braking', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ initial_velocity: '20 m/s', final_velocity: '0', acceleration: '-5 m/s^2' })}`);
  await expect(page.locator(out)).toContainText('Displacement s = 40 m', late);
  await expect(page.locator(out)).toContainText('Time t = 4 s');
});

test('kinematics-solver: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['Ball thrown up: two answers', 'Final velocity v = -5.36656 m/s'],
    ['Fall for 3 seconds', 'Displacement s = 44.145 m'],
    // 100 ÷ 3.6 ÷ 8 = 3.47222
    ['0 to 100 km/h in 8 s', 'Acceleration a = 3.47222 m/s²'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, late);
  }
});

test('kinematics-solver: errors say what to change', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-displacement', '20 m');
  await page.fill('#in-initial_velocity', '15 m/s');
  await page.fill('#in-acceleration', '-9.81 m/s²');
  await expect(result).toContainText('It stops at 11.46788990826 m', late);
  await expect(result).toHaveClass(/error/);
  await page.fill('#in-displacement', '1,000');
  await expect(result).toContainText('with a point for decimals and no other marks', late);
  // An inch mark was dropped once, and 6" became 6 m.
  await page.fill('#in-displacement', '6"');
  await expect(result).toContainText('which is not one of the units', late);
  await expect(result).toHaveClass(/error/);
  await page.fill('#in-displacement', '10 m');
  await page.fill('#in-final_velocity', '5 m/s');
  await expect(result).toContainText('4 of the five values are filled in', late);
  await page.fill('#in-final_velocity', '');
  await page.fill('#in-displacement', '10 m');
  await expect(result).toContainText('Two answers', late);
  await expect(result).not.toHaveClass(/error/);
});
