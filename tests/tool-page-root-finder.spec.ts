import { test, expect, fillLarge } from './fixtures';

const url = '/tools/root-finder/';
const out = '#tool-output';

const link = (params: Record<string, string>) => `${url}?${new URLSearchParams(params)}`;

// OEIS A007493 (x^3 - 2x - 5), A003957 (cos(x) = x), A030178 (x*e^x = 1), A073084 (2^x = x^2);
// the others follow by hand.
test('root-finder: known roots from a link', async ({ page }) => {
  for (const [params, roots] of [
    [{ equation: 'x^3 - 2x - 5 = 0' }, ['2.0945514815423']],
    [{ equation: 'cos(x) = x', from: '0', to: '1' }, ['0.73908513321516']],
    [{ equation: 'x*e^x = 1' }, ['0.56714329040978']],
    [{ equation: '2^x = x^2' }, ['-0.76666469596212', '2', '4']],
    [{ equation: '(x-1)^2 = 0' }, ['1']],
    [{ equation: 'sin(x) = 0.5', from: '0', to: '360', angle: 'degrees' }, ['30', '150']],
    [{ equation: 'x^2 = 4', from: '2', to: '-2' }, ['-2', '2']],
    [{ equation: 'x^2 + 1 = 0' }, []],
  ] as [Record<string, string>, string[]][]) {
    await page.goto(link(params));
    const result = page.locator(out);
    await expect(result).toContainText('Read as', { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
    const text = (await result.textContent())!;
    expect([...text.matchAll(/^x = (\S+)$/gm)].map((m) => m[1])).toEqual(roots);
  }
  await expect(page.locator(out)).toContainText('No real root found from x = -1000000000 to 1000000000');
  await expect(page.locator(out)).toContainText('not a proof');
});

// tan(x) = x: 4.4934094579 (OEIS A115365) and 7.7252518369; the poles are at pi/2, 3pi/2, 5pi/2.
test('root-finder: poles are listed apart from the roots', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await expect(result).toHaveText('');
  await page.fill('#in-equation', 'tan(x) = x');
  await page.fill('#in-from', '0');
  await page.fill('#in-to', '8');
  await expect(result).toContainText('3 real roots found from x = 0 to 8', { timeout: 15000 });
  await expect(result).toContainText('x = 4.4934094579091');
  await expect(result).toContainText('x = 7.7252518369377');
  await expect(result).toContainText('x = 1.57079632679: pole');
  await expect(result).toContainText('Angles are in radians');
});

// Newton's own example of 1669: 2, 2.1, 2.0946. Burden and Faires, table 2.1: 1.5, 1.25, 1.375, ...
test('root-finder: steps of Newton and bisection', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill('#in-equation', 'x^3 - 2x - 5 = 0');
  await page.selectOption('#in-method', 'newton');
  await expect(result).toContainText('Start: missing', { timeout: 15000 });
  await page.fill('#in-start', '2');
  await expect(result).toContainText("Method: Newton's method");
  let text = (await result.textContent())!;
  expect(text).toMatch(/^0 +2 +-1 +10$/m);
  expect(text).toMatch(/^1 +2\.1 +0\.061 +11\.23$/m);
  expect(text).toMatch(/^2 +2\.0945681211042 /m);
  await page.fill('#in-equation', 'x^3 + 4x^2 - 10 = 0');
  await page.selectOption('#in-method', 'bisection');
  await expect(result).toContainText('Bisection needs an interval');
  await page.fill('#in-from', '1');
  await page.fill('#in-to', '2');
  await page.fill('#in-tolerance', '0.0001');
  await expect(result).toContainText('Method: Bisection');
  text = (await result.textContent())!;
  await expect(page.locator('.root-steps')).toContainText('x = (a + b)/2');
  expect(text).toMatch(/^3 +1\.25 +1\.5 +1\.375 +0\.1621$/m);
  expect(text).toMatch(/^13 +1\.36499023438 +1\.365234375 +1\.36511230469 /m);
  expect(text).toContain('in full precision: 1.3652300134141');
  await page.fill('#in-to', '1.2');
  await expect(result).toHaveClass(/error/);
  await expect(result).toContainText('needs different signs');
});

// Expected values: Python decimal with 50 digits (sqrt(2), sqrt(2e12)); 12345678.9 and 0 by hand;
// cos(pi/2) = 0.
test('root-finder: the last digits of bisection and Newton', async ({ page }) => {
  const result = page.locator(out);
  for (const [params, expected] of [
    [{ equation: 'x - 12345678.9', method: 'bisection', from: '0', to: '1e8' }, /^x = 12345678\.9$/m],
    [{ equation: 'x^2 = 2e12', method: 'bisection', from: '1e6', to: '2e6' }, /^x = 1414213\.5623731$/m],
    [{ equation: 'x^2 - 2', method: 'bisection', from: '1', to: '2', tolerance: '1e-15' }, /^x = 1\.4142135623731$/m],
    [{ equation: 'x^3', method: 'newton', start: '1' }, /^x = 1\.37\d+e-10 ± 1\.4e-10$[^]*in full precision: 0$/m],
  ] as [Record<string, string>, RegExp][]) {
    await page.goto(link(params));
    await expect(result).toContainText('1 real root found', { timeout: 15000 });
    await expect(result).toHaveText(expected);
    await expect(result).not.toContainText('Not roots');
  }
  await page.goto(link({ equation: 'tan(x)', method: 'bisection', from: '1', to: '2' }));
  await expect(result).toContainText('x = 1.57079632679: pole', { timeout: 15000 });
  await expect(result).toContainText('The sign changes at x = 1.57079632679, but that is a pole, not a root');
  await page.goto(link({ equation: 'sin(x)', method: 'newton', start: '1.5707963267948966' }));
  await expect(result).toContainText('the slope at x = 1.57079632679 is zero', { timeout: 15000 });
});

test('root-finder: unclear input is refused or has a note', async ({ page }) => {
  await page.goto(link({ equation: 'x^2 = 4' }));
  const result = page.locator(out);
  await expect(result).toContainText('2 real roots', { timeout: 15000 });
  for (const [value, message] of [
    ['log(x) = 2', 'Write ln(x) for the natural logarithm, log10(x) for base 10'],
    ['1/2x = 3', 'a/2b could be (a/2)*b or a/(2*b)'],
    ['x*y = 1', 'only one unknown'],
    ['x > 1', 'set the interval'],
    ['x = 1,500', 'could be 1500 or 1.500'],
    ['x + 😀', '😀'],
    ['x^2 =', 'one side of the equation is empty'],
  ]) {
    await page.fill('#in-equation', value);
    await expect(result).toHaveClass(/error/);
    await expect(result).toContainText(message);
    await page.fill('#in-equation', 'x^2 = 4');
    await expect(result).toContainText('2 real roots');
    await expect(result).not.toHaveClass(/error/);
  }
  await page.fill('#in-equation', '-x^2 = -4');
  await expect(result).toContainText('-x^2 is read as -(x^2)');
  await page.fill('#in-from', '1,5');
  await expect(result).toContainText('Write decimals with a point');
  await page.fill('#in-from', '');
  await fillLarge(page, '#in-equation', 'x+'.repeat(250) + 'x');
  await expect(result).toContainText('500 characters');
  await expect(result).toHaveClass(/error/);
});

// e^-700, atan(1e9) and the multiples of pi: mpmath with 50 digits. The others by hand: 10^-40,
// (x - 1.3)^21 is zero only at 1.3, 0.5^3 = 0.125, and (x^2 - 1)/(x - 1) is x + 1 except at 1.
test('root-finder: tiny roots, high powers, holes and roots next to poles', async ({ page }) => {
  const result = page.locator(out);
  for (const [params, roots, extra] of [
    [{ equation: 'x = 1e-40' }, ['1e-40'], ''],
    [{ equation: 'ln(x) = -700' }, ['9.85967654376e-305'], ''],
    [{ equation: '(x-1.3)^21' }, ['1.3'], ''],
    [{ equation: '(x-0.3)^20' }, ['0.3'], 'touches zero'],
    [{ equation: 'log_0.5(x) = 3' }, ['0.125'], ''],
    [{ equation: '(x^2-1)/(x-1)' }, ['-1'], ''],
    [{ equation: '(x^2-1)/(x-1) = 2' }, [], 'x = 1: hole'],
    [{ equation: 'sin(x)/x = 1' }, [], 'x = 0: hole'],
    [{ equation: 'x/x = 1' }, [], 'except at x = 0, where f has no value'],
    [{ equation: 'tan(x) = 1e9', from: '1', to: '2' }, ['1.5707963257949'], 'x = 1.57079632679: pole'],
  ] as [Record<string, string>, string[], string][]) {
    await page.goto(link(params));
    await expect(result).toContainText('Read as', { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
    await expect(result).toContainText(extra);
    const text = (await result.textContent())!;
    expect([...text.matchAll(/^x = (\S+)$/gm)].map((m) => m[1])).toEqual(roots);
    expect(text).not.toContain('e-324');
    if (!extra.includes('except')) expect(text).not.toContain('double root in this range');
  }
  await page.goto(link({ equation: 'sin(x)', from: '999999999999990', to: '1e15' }));
  await expect(result).toContainText('3 real roots', { timeout: 15000 });
  const found = [...(await result.textContent())!.matchAll(/^x = (\S+) ± (\S+)$/gm)];
  expect(found).toHaveLength(3);
  for (const [i, x] of [999999999999991.60712, 999999999999994.74871, 999999999999997.8903].entries()) {
    expect(Number(found[i][2])).toBeLessThan(0.2);
    expect(Math.abs(Number(found[i][1]) - x)).toBeLessThanOrEqual(Number(found[i][2]));
  }
  await page.goto(link({ equation: 'x^2-2', from: 'abc', to: '2' }));
  await expect(result).toContainText('From: “abc” is not a number. It must be a number, such as 0, -2.5 or 2*pi.', { timeout: 15000 });
});

// The page prints a link as an example; it must work as it is.
test('root-finder: the printed example link works', async ({ page }) => {
  await page.goto(url);
  const example = (await page.locator('pre').allTextContents()).find((t) => t.includes('/tools/root-finder/?'));
  await page.goto(example!.slice(example!.indexOf('/tools/')).trim());
  await expect(page.locator(out)).toContainText('x = 2.0945514815423', { timeout: 15000 });
  await expect(page.locator(out)).not.toHaveClass(/error/);
});

test('root-finder: example chips and reset', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [label, text] of [
    ['cos(x) = x', 'x = 0.73908513321516'],
    ['Several roots and poles', 'x = 4.71238898038: pole'],
    ["Newton's method", 'x = 2.0945514815423'],
    ['Bisection', 'in full precision: 1.3652300134141'],
    ['Degrees', 'x = 150'],
  ]) {
    await page.getByRole('button', { name: label, exact: true }).click();
    await expect(result).toContainText(text, { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
  }
  await page.click('#tool-reset');
  await expect(result).toHaveText('');
});
