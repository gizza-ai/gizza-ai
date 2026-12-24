import { test, expect, fillLarge } from './fixtures';

const url = '/tools/spf-record-validator/';
const out = '#tool-output';
const record = '#in-record';
const included = '#in-included_records';

// By hand from RFC 7208, section 4.6.4: include, a and mx inside it, and mx are 4 lookups.
test('spf-record-validator: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill(record, 'v=spf1 include:_spf.example.com mx ip4:192.0.2.0/24 ~all');
  await expect(result).toContainText('DNS lookups: at least 2 of 10', { timeout: 15000 });
  await page.fill(included, '_spf.example.com v=spf1 a mx ~all');
  await expect(result).toContainText('DNS lookups: 4 of 10');
  expect(((await result.textContent()) ?? '').split('\n').slice(0, 7)).toEqual([
    'Valid SPF record. DNS lookups: 4 of 10. Other senders: softfail (~all).',
    '',
    'Terms, in order (56 characters in total):',
    'include:_spf.example.com = pass for senders that pass the SPF record of _spf.example.com [3 lookups]',
    'mx = pass for the mail servers (MX) of this domain [1 lookup]',
    'ip4:192.0.2.0/24 = pass for 192.0.2.0 to 192.0.2.255 (256 addresses)',
    '~all = softfail for every sender that no earlier term matched',
  ]);
  await page.fill(record, '');
  await expect(result).toHaveText('');
});

// Official RFC 7208 test suite, mech-at-limit (pass) and mech-over-limit (permerror).
test('spf-record-validator: deep link and the limit of 10', async ({ page }) => {
  const at = 'v=spf1 a mx a mx a mx a mx a ptr ip4:1.2.3.4 -all';
  await page.goto(`${url}?${new URLSearchParams({ record: at, included_records: '' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Valid SPF record', { timeout: 15000 });
  await expect(result).toContainText('DNS lookups: 10 of 10');
  await page.fill(record, at.replace('ptr', 'ptr a'));
  await expect(result).toContainText('Not valid: over the limit of 10 DNS lookups');
  await expect(result).toContainText('DNS lookups: 11 of 10');
});

test('spf-record-validator: the example link works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Valid SPF record', { timeout: 15000 });
});

test('spf-record-validator: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, texts] of [
    ['Valid record', ['Valid SPF record. DNS lookups: 3 of 10.']],
    // 2 for a and mx, 3 for one.example, 4 for two.example with five.example, 2 for the others
    ['Too many lookups', ['DNS lookups: at least 11 of 10']],
    ['Common mistakes', ['Not valid: 3 errors. Receivers return permerror. DNS lookups: at least 0 of 10.', 'Did you mean ip4:192.0.2.1?', 'Write ip4:192.0.2.7', 'include:example.com', 'every server on the internet', 'never reached']],
    ['Line from a zone file', ['Valid SPF record', 'include:_spf.example.com = pass']],
  ] as [string, string[]][]) {
    await page.getByRole('button', { name, exact: true }).click();
    for (const text of texts) await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('spf-record-validator: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  for (const [value, text] of [
    ['v=spf1 include:_spf.exam\nple.com -all', 'line break stands for a space'],
    ['v=spf1 a -all\nv=spf1 mx -all', 'There are 2 SPF records here'],
    ['"v=spf1 include:a.example.com" "mx -all"', 'joined without a space'],
    ['"v=spf1 a "\n"mx -all"', 'could be the second part'],
    ['v=spf1 include=example.com -all', 'The mechanism would be include:example.com'],
    ['v=spf1 ip4:192.0.2.5/24 -all', 'covers the whole network 192.0.2.0/24'],
    ['v=spf1 a:a.example.com,mx:b.example.com -all', 'separate them with a space'],
    ['example.com. IN TXT v=spf1 mx -all', 'has no quotes'],
    ['v=spf1 a/24/64 -all', 'a/24//64'],
    ['v=spf1 mx \u2013all', 'a long dash instead of a hyphen (U+2013)'],
    ['example.com', 'does not query DNS'],
    ['v=DMARC1; p=none', 'This is a DMARC record'],
  ]) {
    await page.fill(record, value);
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('spf-record-validator: size limits', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await fillLarge(page, record, `v=spf1${' a'.repeat(4997)}`);
  await expect(result).toContainText('at least 100 DNS lookups', { timeout: 15000 });
  await expect(result).toContainText('4897 more terms were checked but are not listed');
  await fillLarge(page, record, 'é'.repeat(10001));
  await expect(result).toContainText('has 10001 characters; at most 10000', { timeout: 15000 });
  await page.fill(record, 'v=spf1 -all');
  await fillLarge(page, included, 'a\n'.repeat(25001));
  await expect(result).toContainText('included_records has 50002 characters', { timeout: 15000 });
});
