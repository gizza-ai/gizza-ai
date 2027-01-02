import { test, expect, fillLarge } from './fixtures';

const url = '/tools/area-under-curve/';
const out = '#tool-output';
const link = (params: Record<string, string>) => `${url}?${new URLSearchParams(params)}`;

// Exact values: 2.25 = 2.5 - 0.25 by hand; 1/x diverges; sqrt(pi) (Gauss); pi/2 (Dirichlet).
test('area-under-curve: functions from a link', async ({ page }) => {
  const result = page.locator(out);
  for (const [params, start] of [
    [{ function: 'x^3 - x', from: '-1', to: '2' }, 'Integral (signed): 2.25\nTotal area (unsigned): 2.75\n  above the x-axis: 2.5\n  below the x-axis: 0.25\nError estimate: '],
    [{ function: 'e^(-x^2)', from: '-inf', to: 'inf' }, 'Integral (signed): 1.77245385091\nTotal area: the same'],
    [{ function: '1/sqrt(x)', from: '0', to: '1' }, 'Integral (signed): 2\n'],
    [{ function: 'sin(x)/x', from: '0', to: 'inf' }, 'Integral (signed): 1.57079632679\nTotal area (unsigned): infinite\n'],
    // 1/k; 2 - 2e-5; 10/ln(2)^0.1; 1 - cos(1e15) with mpmath
    [{ function: 'e^(-1e-9*x)', from: '0', to: 'inf' }, 'Integral (signed): 1000000000\n'],
    [{ function: '1/sqrt(1-x)', from: '0', to: '0.9999999999' }, 'Integral (signed): 1.99998 ± '],
    [{ function: '1/(x*ln(x)^1.1)', from: '2', to: 'inf' }, 'Integral (signed): 10.37331232 ± '],
    [{ function: 'sin(x)', from: '0', to: '1e15' }, 'Integral (signed): 1.51319373779\n'],
    [{ data: '1/2,5\n1,6\n2,7' }, 'Integral (signed), trapezoid rule: 9.25\n'],
    [{ function: '1/x', from: '-1', to: '1' }, 'The integral diverges: it has no value.\nTotal area (unsigned): infinite\n- at x = 0: '],
  ] as [Record<string, string>, string][]) {
    await page.goto(link(params));
    await expect(result).toContainText('Read as', { timeout: 15000 });
    await expect(result).not.toHaveClass(/error/);
    expect((await result.textContent())!.startsWith(start)).toBe(true);
    await expect(page.locator('.auc-plot img')).toBeVisible();
  }
});

test('area-under-curve: the link shown on the page works', async ({ page }) => {
  await page.goto(url);
  const example = page.locator('.tool-cli-code').nth(1);
  await expect(example).toContainText('from=-1&to=2');
  await page.goto(url + '?' + (await example.textContent())!.trim().split('?')[1]);
  await expect(page.locator(out)).toContainText('Integral (signed): 2.25', { timeout: 15000 });
});

// scipy.integrate.trapezoid and simpson: 22 and 21.3333333333
test('area-under-curve: pasted data', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await fillLarge(page, '#in-data', 'x;y\n0;0\n1;1\n2;4\n3;9\n4;16');
  await expect(result).toContainText('Integral (signed), trapezoid rule: 22', { timeout: 15000 });
  const text = (await result.textContent())!;
  expect(text).toContain("Integral (signed), Simpson's rule: 21.3333333333\n");
  expect(text).toContain('Read as: 5 points, evenly spaced by 1, from (0, 0) to (4, 16)');
  expect(text).toContain('- Line 1 was taken as a heading and left out: “x;y”.');
  const plot = page.locator('.auc-plot img');
  await expect(plot).toHaveAttribute('alt', /5 points, trapezoid rule/);
  expect(await plot.evaluate((i: HTMLImageElement) => i.naturalWidth)).toBeGreaterThan(0);
  await expect(page.locator('.auc-plot a')).toHaveAttribute('download', 'area-under-curve.svg');
});

test('area-under-curve: unclear input is refused with advice', async ({ page }) => {
  const result = page.locator(out);
  for (const [params, message] of [
    [{ function: '1/2x', from: '1', to: '2' }, '1/(2x)'],
    [{ function: 'log(x)', from: '1', to: '2' }, 'Write ln(x), log10(x)'],
    [{ function: 'x', from: '0', to: '1,500' }, 'Write “1.500” or “1500”'],
    [{ function: 'sqrt(x)', from: '-1', to: '1' }, 'no real value from x = -1 to x = 0'],
    [{ function: 'x^2', from: '0' }, 'To is missing'],
    [{ data: '0,0\n1,1_000' }, '“1_000”'],
    [{ function: 'sin(x^2)', from: '0', to: '1000' }, 'goes up and down'],
    [{ data: '0,5 1,25\n1,5 2,25' }, 'Write a semicolon between x and y'],
  ] as [Record<string, string>, string][]) {
    await page.goto(link(params));
    await expect(result).toHaveClass(/error/, { timeout: 15000 });
    await expect(result).toContainText(message);
    await expect(page.locator('.auc-plot')).toBeHidden();
  }
});
