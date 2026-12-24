import { test, expect } from './fixtures';

async function runWasm(
  page: any,
  expression = 'sin(90) + cos(0)',
  variables = '',
  angleUnit = 'degrees',
  precision = '12',
  notation = 'auto',
  complexForm = 'rectangular',
  groupDigits = 'false',
  outputFormat = 'text',
) {
  return await page.evaluate(async (args) => {
    const mod = await import('/tools/scientific-calculator/gizza_ai_scientific_calculator_web.js');
    await mod.default('/tools/scientific-calculator/gizza_ai_scientific_calculator_web_bg.wasm');
    return mod.run(
      args.expression,
      args.variables,
      args.angleUnit,
      args.precision,
      args.notation,
      args.complexForm,
      args.groupDigits,
      args.outputFormat,
    );
  }, { expression, variables, angleUnit, precision, notation, complexForm, groupDigits, outputFormat });
}

async function outputText(page): Promise<string> {
  return ((await page.locator('#tool-output').textContent()) ?? '').trim();
}

test('scientific-calculator wasm evaluates exact scientific and complex outputs', async ({ page }) => {
  await page.goto('/tools/scientific-calculator/');
  await page.waitForSelector('#in-expression');

  await expect(runWasm(page)).resolves.toBe('2');
  await expect(runWasm(page, 'sqrt(-1)', '', 'radians')).resolves.toBe('i');
  await expect(runWasm(page, 'x = 7\ny = x^2\ny + ans', '', 'radians')).resolves.toBe('x = 7 -> 7\ny = x^2 -> 49\n98');
});

test('scientific-calculator page renders output and honors non-default checkbox', async ({ page }) => {
  await page.goto('/tools/scientific-calculator/');
  await page.fill('#in-expression', '10000 + 5');
  await page.fill('#in-variables', '');
  await page.selectOption('#in-angle_unit', 'radians');
  await page.fill('#in-precision', '12');
  await page.selectOption('#in-notation', 'auto');
  await page.selectOption('#in-complex_form', 'rectangular');
  await page.check('#in-group_digits');
  await page.selectOption('#in-output_format', 'text');

  await expect(page.locator('#tool-output')).toHaveText('10,005', { timeout: 15_000 });
});

test('scientific-calculator deep-link pre-fills and returns JSON', async ({ page }) => {
  const params = new URLSearchParams({
    expression: 'sqrt(-1)',
    variables: '',
    angle_unit: 'radians',
    precision: '12',
    notation: 'auto',
    complex_form: 'rectangular',
    group_digits: 'false',
    output_format: 'json',
  });

  await page.goto(`/tools/scientific-calculator/?${params.toString()}`);
  await expect(page.locator('#in-expression')).toHaveValue('sqrt(-1)', { timeout: 15_000 });
  await expect(page.locator('#in-output_format')).toHaveValue('json');
  await expect(page.locator('#tool-output')).toContainText('"result": "i"', { timeout: 15_000 });
  await expect(page.locator('#tool-output')).toContainText('"imaginary": 1');

  const cli = (await page.locator('.tool-cli-code').first().textContent())!.trim();
  expect(cli).toContain('gizza tool scientific-calculator');
  expect(cli).not.toContain('TODO');
  expect(cli).not.toContain('gizza.ai');
  expect(await outputText(page)).toContain('"input": "sqrt(-1)"');
});

test('scientific-calculator wasm gives standard precedence, branches and digits', async ({ page }) => {
  await page.goto('/tools/scientific-calculator/');
  await page.waitForSelector('#in-expression');

  // Expected values: Python 3 (math, cmath, int).
  for (const [expression, expected] of [
    ['-2^2', '-4'],
    ['2^-3^2', '0.001953125'],
    ['1.6e-19', '1.6e-19'],
    ['1e12/7', '142857142857'],
    ['ln(-1)', '3.14159265359i'],
    ['cbrt(-8)', '-2'],
    ['lcm(1e10,1e10+1)', '100000000010000000000'],
  ]) {
    await expect(runWasm(page, expression, '', 'radians'), expression).resolves.toBe(expected);
  }
  await expect(runWasm(page, '1+i', '', 'radians', '12', 'auto', 'polar')).resolves.toBe(
    '1.41421356237 ∠ 0.785398163397 rad',
  );
});

test('scientific-calculator page explains bad input and deep nesting', async ({ page }) => {
  await page.goto('/tools/scientific-calculator/');
  await page.fill('#in-expression', 'exp(1)');
  await expect(page.locator('body')).toContainText('use e^x', { timeout: 15_000 });

  const nested = (n: number) => '('.repeat(n) + '1' + ')'.repeat(n);
  await expect(runWasm(page, nested(1000), '', 'radians')).resolves.toBe('1');
  const message = (expression: string) => runWasm(page, expression, '', 'radians').then(String, String);
  expect(await message(nested(2000))).toContain('nested too deeply');
  expect(await message('2^'.repeat(50_000) + '1')).toContain('nested too deeply');
});

test('scientific-calculator wasm rounds like exact arithmetic', async ({ page }) => {
  await page.goto('/tools/scientific-calculator/');
  await page.waitForSelector('#in-expression');

  // Expected values: Python 3 fractions, and decimal with ROUND_HALF_UP.
  for (const [expression, expected, unit, precision, notation] of [
    ['floor(0.57*100)', '57', 'radians', '12', 'auto'],
    ['floor(log(1000,10))', '3', 'radians', '12', 'auto'],
    ['floor(1000^(1/3))', '10', 'radians', '12', 'auto'],
    ['1 % 0.1', '0', 'radians', '12', 'auto'],
    ['asin(2sin(30))', '90', 'degrees', '12', 'auto'],
    ['floor(tan(45))', '1', 'degrees', '12', 'auto'],
    ['10.25/2', '5.13', 'radians', '2', 'fixed'],
    ['2.675', '2.68', 'radians', '2', 'fixed'],
    ['2.5', '3', 'radians', '1', 'auto'],
  ]) {
    await expect(runWasm(page, expression, '', unit, precision, notation), expression).resolves.toBe(expected);
  }
});

test('scientific-calculator wasm keeps typed decimals exact', async ({ page }) => {
  await page.goto('/tools/scientific-calculator/');
  await page.waitForSelector('#in-expression');

  // Expected values: Python 3 decimal and fractions.
  for (const [expression, expected, precision] of [
    ['100000.1 - 100000', '0.1', '12'],
    ['mod(100000.1, 1)', '0.1', '12'],
    ['1234567.89 - 1234567', '0.89', '12'],
    ['1/3*3', '1', '12'],
    ['1/7', '0.142857142857142857142857142857', '30'],
    ['sqrt(2)*1e6 - 1414213', '0.562373095', '12'],
  ]) {
    await expect(runWasm(page, expression, '', 'radians', precision), expression).resolves.toBe(expected);
  }
  const message = (expression: string) => runWasm(page, expression, '', 'radians').then(String, String);
  expect(await message('log(5,0)')).toContain('base 0');
  expect(await message('log(1,000)')).toContain('write 1000 without the comma');
  expect(await message('max(1,500, 2,000)')).toContain('thousands comma');
  expect(await message('1e-200^2')).toContain('too small');
  expect(await message('1e400 - 1e400')).toContain('too large');
  await expect(runWasm(page, 'max(1,500)', '', 'radians')).resolves.toBe('500');
});

test('scientific-calculator page names the failing line', async ({ page }) => {
  await page.goto('/tools/scientific-calculator/');
  await page.fill('#in-expression', '1+1\n2+\n3');
  await expect(page.locator('body')).toContainText("line 2 ('2+')", { timeout: 15_000 });

  const message = (expression: string, variables = '') =>
    runWasm(page, expression, variables, 'radians').then(String, String);
  expect(await message('1+1', 'r = 5\nbad line here')).toContain("variables, line 2 ('bad line here')");
  expect(await message('1/(1/0)')).toContain('division by zero');
});

test('scientific-calculator page rejects percent-style input', async ({ page }) => {
  await page.goto('/tools/scientific-calculator/');
  await page.fill('#in-expression', '100 - 20% + 5');
  await expect(page.locator('body')).toContainText('write 20/100 for 20 percent', { timeout: 15_000 });

  const message = (expression: string) => runWasm(page, expression, '', 'radians').then(String, String);
  for (const expression of ['20% + 5', '200 + 10% - 5', '50% 200', '200*10%']) {
    expect(await message(expression), expression).toContain('% means modulo');
  }
  expect(await message('1 000')).toContain('(1 and 000)');
  expect(await message('2+2=')).toContain('leave out the = at the end and write 2+2');

  // Expected values: Python 3 math.fmod, fractions, and decimal with ROUND_HALF_UP.
  for (const [expression, expected] of [
    ['17 % 5', '2'],
    ['7 % -3', '1'],
    ['sin(pi)+1e-16', '1e-16'],
    ['(9251.508 * (3942.65 + 5955.900)) - 0.23475', '91576514.2787'],
  ]) {
    await expect(runWasm(page, expression, '', 'radians'), expression).resolves.toBe(expected);
  }
  // Three levels per bracket, checked against a real wasm stack.
  const nested = (n: number) => '2(3+'.repeat(n) + '1' + ')'.repeat(n);
  expect(await message(nested(333))).toMatch(/^[\d.]+e\d+$/);
  expect(await message(nested(450))).toContain('nested too deeply');
});
