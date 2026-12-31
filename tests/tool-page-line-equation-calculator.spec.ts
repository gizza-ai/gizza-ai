import { test, expect, fillLarge } from './fixtures';

const url = '/tools/line-equation-calculator/';
const out = '#tool-output';

// Slope 1/3 is the example of the task; all other values follow by hand from y - 2 = (x - 1)/3.
test('line-equation-calculator: exact result for two points', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.fill('#in-point', '(1, 2)');
  await expect(result).toContainText('Only one point was entered. Add “Second point”, “Slope” or “y-intercept”.', { timeout: 15000 });
  await page.fill('#in-point2', '(4, 3)');
  await expect(result).toContainText('Midpoint');
  expect(await result.textContent()).toBe(
    'y = (1/3)x + 5/3\n\nRead as: the line through (1, 2) and (4, 3)\n\nSlope-intercept form: y = (1/3)x + 5/3\nIn decimals: y ≈ 0.3333333333x + 1.666666667\nPoint-slope form: y - 2 = (1/3)(x - 1), from the point (1, 2)\nStandard form: x - 3y = -5\n\nSlope: 1/3 ≈ 0.3333333333\nAngle with the x-axis: ≈ 18.43494882°\ny-intercept: (0, 5/3) ≈ (0, 1.666666667)\nx-intercept: (-5, 0)\n\nDistance between the points: √10 ≈ 3.162277660\nMidpoint: (5/2, 5/2) = (2.5, 2.5)\n\nSteps\n1. Slope: m = (y2 - y1)/(x2 - x1) = (3 - 2)/(4 - 1) = 1/3\n2. Intercept: b = y1 - m × x1 = 2 - (1/3) × 1 = 5/3\n3. x-intercept: x = -b/m = (-5/3)/(1/3) = -5\n4. Standard form: multiply by 3 and put x and y on one side: x - 3y = -5\n5. Distance: √(3² + 1²) = √10 ≈ 3.162277660',
  );
});

// OpenStax College Algebra, section 2.2, examples 9 to 16.
test('line-equation-calculator: OpenStax examples in every input form', async ({ page }) => {
  for (const [params, expected] of [
    [{ slope: '-3/4', intercept: '-4' }, 'y = -(3/4)x - 4'],
    [{ point: '(4, 8)', slope: '-3' }, 'y = -3x + 20'],
    [{ point: '(3, 4)', point2: '(0, -3)' }, 'y = (7/3)x - 3'],
    [{ point: '(1/4, -2)', slope: '-6' }, 'Standard form: 12x + 2y = -1'],
    [{ point: '(1, -3)', point2: '(1, 4)' }, 'Slope: undefined'],
    [{ equation: '5x + 3y = 1', through: '(3, 5)' }, 'Parallel through (3, 5): y = -(5/3)x + 10'],
    [{ equation: '5x - 3y + 4 = 0', through: '(-4, 1)' }, 'Perpendicular through (-4, 1): y = -(3/5)x - 7/5'],
  ] as [Record<string, string>, string][]) {
    await page.goto(`${url}?${new URLSearchParams(params)}`);
    await expect(page.locator(out)).toContainText(expected, { timeout: 15000 });
    await expect(page.locator(out)).not.toHaveClass(/error/);
  }
});

test('line-equation-calculator: unclear input is refused or has a note', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ point: '(1, 2)', slope: '1/3' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('y = (1/3)x + 5/3', { timeout: 15000 });
  for (const [value, message] of [
    ['1,500', '“Slope”: “1,500” could be 1500 or the decimal 1.500'],
    ['none', 'Enter 0 for a horizontal line or undefined for a vertical line'],
    ['45°', 'not as an angle'],
    ['1/0', 'For a vertical line, enter undefined'],
    ['é', 'is not supported'],
  ]) {
    await page.fill('#in-slope', value);
    await expect(result).toContainText(message);
    await expect(result).toHaveClass(/error/);
  }
  await page.fill('#in-slope', '1,5');
  await expect(result).toContainText('“1,5” was read as the decimal 1.5.');
  await expect(result).not.toHaveClass(/error/);
  await page.fill('#in-slope', '');
  await page.fill('#in-point', '');
  await page.fill('#in-equation', 'y = 1/2x + 3');
  await expect(result).toContainText('“1/2x” was read as “1/2” times “x”.');
  await page.fill('#in-point', '(1, 1)');
  await expect(result).toContainText('enter it in “Parallel and perpendicular through”');
  await fillLarge(page, '#in-equation', 'x'.repeat(501));
  await expect(result).toContainText('At most 500 characters');
});

// OpenStax College Algebra 4.1 writes the y-intercept as the point (0, b), so (0,5) means b = 5.
// The distance is 12345678901234567889 × √2 from Python (decimal, 60 digits); the rest is by hand.
test('line-equation-calculator: points, functions and long distances', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ slope: '1', intercept: '(0,5)' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('“y-intercept”: “(0,5)” could be a point', { timeout: 15000 });
  await expect(result).toContainText('Enter only the y value: 5 for (0, 5).');
  await expect(result).toHaveClass(/error/);
  await page.fill('#in-intercept', '5');
  await expect(result).toContainText('Slope-intercept form: y = x + 5');
  await expect(result).not.toHaveClass(/error/);
  for (const [params, expected] of [
    [{ point: '1,234.5', slope: '1' }, '“1,234.5” was read as a point with x and y, not as one number with a thousands comma.'],
    [{ equation: 'x + y(x) = 3' }, '“y(x)” was read as y, a function of x, not as y times x.'],
    [{ point: '(12345678901234567890, 1)', point2: '(1, 12345678901234567890)' }, '≈ 17459426538829296124'],
  ] as [Record<string, string>, string][]) {
    await page.goto(`${url}?${new URLSearchParams(params)}`);
    await expect(result).toContainText(expected, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
});

// The page prints a link as an example; it must work as it is.
test('line-equation-calculator: the printed example link works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('pre').allTextContents()).find((t) => t.includes('/tools/line-equation-calculator/?'));
  await page.goto(link!.slice(link!.indexOf('/tools/')).trim());
  await expect(page.locator(out)).toContainText('Perpendicular through (0, 0): y = -3x', { timeout: 15000 });
  await expect(page.locator(out)).not.toHaveClass(/error/);
});

test('line-equation-calculator: example chips and reset', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['Two points', 'x - 3y = -5'],
    ['Point and slope', '12x + 2y = -1'],
    ['Slope and y-intercept', 'y = -(3/4)x - 4'],
    ['Perpendicular through a point', 'y = -(3/5)x - 7/5'],
    ['Vertical line', 'x = 1'],
  ]) {
    await page.getByRole('button', { name: label, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
  await page.click('#tool-reset');
  await expect(result).toHaveText('');
});
