import { test, expect, fillLarge } from './fixtures';

const url = '/tools/error-propagation/';
const out = '#tool-output';
const resistance = 'V = 4.9990(32)\nI = 0.0196610(95)\nphi = 1.04446(75)';

// GUM (JCGM 100:2008) H.2 without correlations: R = 127.732, u = 0.195 from unrounded input
// (table H.5). For the rounded input, the Python package uncertainties 3.3.0 gives 0.19412.
test('error-propagation: exact result and contributions', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-formula', 'R = V/I*cos(phi)');
  await page.fill('#in-values', resistance);
  await expect(result).toContainText('R = 127.73 ± 0.19', { timeout: 15000 });
  const text = (await result.textContent()) ?? '';
  expect(text).toContain('Value, unrounded:         127.732169928\nUncertainty, unrounded:   0.194117890168\n');
  expect(text).toContain('Short notation:           127.73(19)\n');
  expect(text).toMatch(/\nphi +0\.00075 +-219\.85 +0\.1649 +72\.1%\n/);
  expect(text).toContain('Angles are in radians');
  // The correlations of table H.2 lower it to 0.07 (0.071 in table H.3).
  await page.fill('#in-correlations', 'r(V, I) = -0.36\nr(V, phi) = 0.86\nr(I, phi) = -0.65');
  await expect(result).toContainText('R = 127.732 ± 0.070');
  await expect(result).toContainText('Share of the correlations: -669.5%');
  await page.selectOption('#in-digits', '1');
  await expect(result).toContainText('R = 127.73 ± 0.07');
  await page.fill('#in-coverage_factor', '2');
  await expect(result).toContainText('R = 127.7 ± 0.1');
});

// uncertainties 3.3.0: asin(sin(30 ± 0.5)/(1.33 ± 0.01)) in degrees is 22.0824 ± 0.3924.
test('error-propagation: deep link in degrees', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ formula: 'asin(sin(a)/n)', values: 'a = 30 ± 0.5\nn = 1.33 ± 0.01', angle_unit: 'degrees' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Result = 22.08 ± 0.39', { timeout: 15000 });
  await expect(result).toContainText('sin was calculated for 30 degrees');
  await page.selectOption('#in-angle_unit', 'radians');
  await expect(result).toContainText('30 rad. If your angles are in degrees');
});

test('error-propagation: a zero slope is a warning, a cancelled variable is not', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ formula: 'x^2', values: 'x = 0 ± 0.1' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('so the formula gives ± 0, which is wrong', { timeout: 15000 });
  await page.fill('#in-formula', 'x - x');
  await expect(result).toContainText('Result = 0 (no uncertainty)');
  await expect(result).not.toContainText('Warning');
  await page.fill('#in-formula', '1/x');
  await expect(result).toContainText('divides by zero');
  await expect(result).toHaveClass(/error/);
});

test('error-propagation: two readings are refused or named', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ formula: '2x', values: 'x = 5,1 ± 0,2' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Result = 10.20 ± 0.40', { timeout: 15000 });
  await expect(result).toContainText('Formula read as 2*x.');
  await expect(result).toContainText('x: 5,1 was read as 5.1.');
  for (const [field, value, message] of [
    ['values', 'x = 1,500 ± 20', 'could be 1500 or 1.500'],
    ['values', 'x = 5.1 ± 0.2 × 10^-3', 'does the power of ten belong to both numbers?'],
    ['values', 'x = 5.1 ± 0.2 mA', 'Leave out units'],
    ['formula', 'log(x)', 'Write ln(x)'],
    ['formula', '1/2x', 'two readings'],
  ]) {
    const input = page.locator(`#in-${field}`);
    const before = await input.inputValue();
    await input.fill(value);
    await expect(result).toContainText(message);
    await expect(result).toHaveClass(/error/);
    await input.fill(before);
    await expect(result).toContainText('10.20 ± 0.40');
  }
});

// 250 times x: the slope is 250.
test('error-propagation: longest input', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-values', 'x = 1 ± 0.1');
  await fillLarge(page, '#in-formula', `x${' + x'.repeat(249)}`);
  await expect(result).toContainText('Result = 250 ± 25', { timeout: 15000 });
  await fillLarge(page, '#in-formula', `x${' + x'.repeat(250)}`);
  await expect(result).toContainText('At most 1000 characters', { timeout: 15000 });
});

test('error-propagation: example chips give the results on the page', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['g from a pendulum', 'g = 9.811 ± 0.044'],
    ['Resistance with correlated readings', 'R = 127.732 ± 0.070'],
    ['Refraction in degrees', 'b = 22.1 ± 0.4'],
  ]) {
    await page.getByRole('button', { name: label }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
});

// The sum of a constant and a normal variable: 68% is within 3 ± 0.1. For x^2, 0.01 times the
// 84.13% point of chi-squared with 1 degree of freedom (1.987) is added to 2.
test('error-propagation: a correlation with an exact value has no effect', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ formula: 'x+y', values: 'y = 2; x = 1 ± 0.1', correlations: 'x,y=0.9' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Result = 3.00 ± 0.10', { timeout: 15000 });
  await expect(result).toContainText('which agrees.');
  await expect(result).toContainText('The correlation of x and y has no effect');
  await expect(result).not.toContainText('Warning');
  await page.fill('#in-formula', 'x^2+y');
  for (const values of ['y = 2\nx = 0 ± 0.1', 'x = 0 ± 0.1\ny = 2']) {
    await page.fill('#in-values', values);
    await expect(result).toContainText(/between 2\.000\d* and 2\.0(19|20)\d*\. Use that range/);
  }
});

// Brackets: GUM 7.2.2, forms 2 and 3. Covariance: GUM 5.2.2, equation (14).
test('error-propagation: unclear brackets, covariances and signs', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ formula: 'x', values: 'x = 0.0123(1.5)' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Write 0.0123 ± 1.5 if', { timeout: 15000 });
  await expect(result).toContainText('or 0.0123 ± 0.00015 if');
  await page.fill('#in-values', 'x == 5 ± 1');
  await expect(result).toContainText('Result = 5.0 ± 1.0');
  await expect(result).toContainText('x: == was read as =.');
  await page.fill('#in-formula', 'x*1e300');
  await expect(result).toContainText('Result = (5.0 ± 1.0) × 10^300');
  await page.fill('#in-correlations', 'cov(x,y)=0.005');
  await expect(result).toContainText('Divide the covariance by both uncertainties');
  await expect(page.locator('body')).toContainText('A half is rounded away from zero');
});
