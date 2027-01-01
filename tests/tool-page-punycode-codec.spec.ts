import { test, expect, fillLarge } from './fixtures';

const url = '/tools/punycode-codec/';
const out = '#tool-output';

// Python package idna 3.10 (uts46=True): bücher.de is xn--bcher-kva.de.
test('punycode-codec: exact text for one name', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-input', 'bücher.de');
  const result = page.locator(out);
  await expect(result).toContainText('xn--bcher-kva.de', { timeout: 15000 });
  expect(await result.textContent()).toBe(
    'xn--bcher-kva.de\n\nUnicode: bücher.de\nASCII: xn--bcher-kva.de\nUTS 46 (browsers): valid\nStrict IDNA 2008: valid\n' +
      'Label bücher = xn--bcher-kva (Latin)\nLabel de (Latin)',
  );
});

test('punycode-codec: deep link with every parameter', async ({ page }) => {
  // Python: 'mnchen-3ya'.encode().decode('punycode') is münchen.
  await page.goto(`${url}?input=mnchen-3ya&direction=to_unicode&mode=raw`);
  const result = page.locator(out);
  await expect(result).toContainText('Punycode: mnchen-3ya', { timeout: 15000 });
  expect(await result.textContent()).toBe('münchen\n\nUnicode: münchen\nPunycode: mnchen-3ya');
  await expect(page.locator('#in-direction')).toHaveValue('to_unicode');
  await expect(page.locator('#in-mode')).toHaveValue('raw');
});

test('punycode-codec: the example link on the page works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: '?' }).first().textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('UTS 46', { timeout: 15000 });
  await expect(page.locator(out)).not.toHaveClass(/error/);
});

test('punycode-codec: example chips', async ({ page }) => {
  await page.goto(url);
  for (const [name, text] of [
    ['bücher.de', 'xn--bcher-kva.de'],
    ['Decode a list', 'россия.рф'],
    ['Mixed scripts', 'Cyrillic (а U+0430)'],
  ]) {
    await page.getByRole('button', { name, exact: true }).click();
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('punycode-codec: a list with a URL, an address and a wrong name', async ({ page }) => {
  await page.goto(url);
  await page.fill('#in-input', 'https://bücher.de/käse\ninfo@straße.de\nxn--abc-.de');
  const result = page.locator(out);
  await expect(result).toContainText('3 names: 2 converted, 1 not valid.', { timeout: 15000 });
  const text = (await result.textContent()) ?? '';
  expect(text).toContain('\n\nhttps://xn--bcher-kva.de/käse\ninfo@xn--strae-oqa.de\n(not converted) xn--abc-.de\n\n');
  // Python 3.13, built-in idna codec: straße.de is strasse.de.
  expect(text).toContain('into "strasse.de", which is a different name');
  expect(text).toContain('"xn--abc-" decodes to "abc", which is plain ASCII');
});

test('punycode-codec: direction, unclear input and mistakes', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  for (const [input, text] of [
    ['my domain.com', 'contains a space'],
    ['bcher-kva', 'it stands for "bücher"'],
    ['bücher.xn--p1ai', 'has both xn-- labels and Unicode labels'],
    ['b?cher.de', 'If it stands for a letter that was lost'],
    ['☕.us', 'Strict IDNA 2008: refused'],
    ['a..b', 'there is an empty label'],
  ]) {
    await page.fill('#in-input', input);
    await expect(result).toContainText(text, { timeout: 15000 });
  }
  await page.fill('#in-input', 'xn--bcher-kva.de');
  await page.selectOption('#in-direction', 'to_ascii');
  await expect.poll(async () => ((await result.textContent()) ?? '').split('\n')[0], { timeout: 15000 }).toBe('xn--bcher-kva.de');
  await page.selectOption('#in-mode', 'raw');
  await page.selectOption('#in-direction', 'auto');
  await expect(result).toContainText('Use mode idna, or remove the prefix', { timeout: 15000 });
  await page.fill('#in-input', '');
  await expect(result).toHaveText('');
});

test('punycode-codec: limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  const list = (n: number) => Array.from({ length: n }, (_, i) => `bücher${i}.de`).join('\n');
  await fillLarge(page, '#in-input', list(1000));
  await expect(result).toContainText('1000 names: 1000 converted, 0 not valid.', { timeout: 30000 });
  await fillLarge(page, '#in-input', list(1001));
  await expect(result).toContainText('The input has 1001 names; the limit is 1000.', { timeout: 30000 });
});
