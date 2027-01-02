import { test, expect, fillLarge } from './fixtures';

const url = '/tools/derivative-calculator/';
const out = '#tool-output';

// x^3*sin(2x): product rule by hand. At pi/4 cos(2x) = 0 and sin(2x) = 1, so the slope is 3*(pi/4)^2.
test('derivative-calculator: exact result with steps', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.fill('#in-expression', 'x^3 * sin(2x)');
  await page.fill('#in-at', 'pi/4');
  await expect(result).toContainText('At x = pi/4', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    "f'(x) = 2*x^3*cos(2*x) + 3*x^2*sin(2*x)\n\nAt x = pi/4: 3*pi^2/16 ≈ 1.8505508252\nThe function there: 0.48447307313\n\nRead as: f = x^3*sin(2*x), with respect to x\n\nSteps\n1. Power rule: d/dx [x^3] = 3*x^2\n2. Constant multiple rule with x' = 1: d/dx [2*x] = 2\n3. Chain rule and derivative of sin, sin(u)' = cos(u)*u', u = 2*x: d/dx [sin(2*x)] = 2*cos(2*x)\n4. Product rule, (u*v)' = u'*v + u*v': d/dx [x^3*sin(2*x)] = 2*x^3*cos(2*x) + 3*x^2*sin(2*x)\n\nNotes\n- Angles are in radians.",
  );
});

// OpenStax Calculus Volume 1, chapter 3 (rules and examples); the last three follow by hand.
test('derivative-calculator: known derivatives from a link', async ({ page }) => {
  for (const [params, expected] of [
    [{ expression: 'ln(x)' }, "f'(x) = 1/x"],
    [{ expression: 'tan(x)' }, "f'(x) = sec(x)^2"],
    [{ expression: 'arctan(x)' }, "f'(x) = 1/(x^2 + 1)"],
    [{ expression: '2^x' }, "f'(x) = 2^x*ln(2)"],
    [{ expression: 'x^x', at: '1' }, "f'(x) = x^x*(ln(x) + 1)\n\nAt x = 1: 1"],
    [{ expression: 'sin(2t) + cos(3t)', at: 'pi/6' }, 'At t = pi/6: -2'],
    [{ expression: 'x^5', order: '3' }, "f'''(x) = 60*x^2"],
    [{ expression: 'x^2*y^3', variable: 'y', at: 'x = 2, y = 1' }, '∂f/∂y = 3*x^2*y^2\n\nAt x = 2, y = 1: 12'],
  ] as [Record<string, string>, string][]) {
    await page.goto(`${url}?${new URLSearchParams(params)}`);
    await expect(page.locator(out)).toContainText(expected, { timeout: 15000 });
    await expect(page.locator(out)).not.toHaveClass(/error/);
  }
});

test('derivative-calculator: unclear input is refused or has a note', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ expression: 'x^2' })}`);
  const result = page.locator(out);
  await expect(result).toContainText("f'(x) = 2*x", { timeout: 15000 });
  for (const [value, message] of [
    ['log(x)', 'log has two meanings. Write ln(x) for the natural logarithm, log10(x) for base 10'],
    ['1/2x', 'a/2b could be (a/2)*b or a/(2*b)'],
    ['e^2x', 'Write e^(2*x) or e^2*x'],
    ['xy', 'For a product, write x*y'],
    ['sin^-1(x)', 'asin(x)'],
    ['1,500', 'could be 1500 or 1.500'],
    ['x + 😀', '😀'],
    ['x^2 +', 'something is missing after “+”'],
  ]) {
    await page.fill('#in-expression', value);
    await expect(result).toHaveClass(/error/);
    await expect(result).toContainText(message);
    await page.fill('#in-expression', 'x^2');
    await expect(result).toContainText("f'(x) = 2*x");
    await expect(result).not.toHaveClass(/error/);
  }
  await page.fill('#in-expression', '-x^2');
  await expect(result).toContainText('-x^2 is read as -(x^2)');
  await page.fill('#in-order', '11');
  await expect(result).toContainText('from 1 to 10');
  await expect(result).toHaveClass(/error/);
  await page.fill('#in-order', '2');
  await expect(result).toContainText("f''(x) = -2");
  await fillLarge(page, '#in-expression', 'x+'.repeat(250) + 'x');
  await expect(result).toContainText('500 characters');
  await expect(result).toHaveClass(/error/);
});

// The page prints a link as an example; it must work as it is.
test('derivative-calculator: the printed example link works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('pre').allTextContents()).find((t) => t.includes('/tools/derivative-calculator/?'));
  await page.goto(link!.slice(link!.indexOf('/tools/')).trim());
  await expect(page.locator(out)).toContainText('At x = pi/4: 3*pi^2/16', { timeout: 15000 });
  await expect(page.locator(out)).not.toHaveClass(/error/);
});

test('derivative-calculator: example chips and reset', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['Product and chain rule', "f'(x) = 2*x^3*cos(2*x) + 3*x^2*sin(2*x)"],
    ['Quotient rule', 'Read as: f = x/(2*x + 3)^3'],
    ['Partial derivative', 'At x = 2, y = 0: 6'],
    ['Second derivative', 'At x = 1: 0'],
    ['x to the power x', '≈ 6.77258872224'],
  ]) {
    await page.getByRole('button', { name: label, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
  await page.click('#tool-reset');
  await expect(result).toHaveText('');
});
