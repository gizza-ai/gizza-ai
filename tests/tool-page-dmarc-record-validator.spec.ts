import { test, expect, fillLarge } from './fixtures';

const url = '/tools/dmarc-record-validator/';
const out = '#tool-output';
const record = '#in-record';
const domain = '#in-domain';

// RFC 9989, section 4.7: np falls back to sp, and t=y lowers each policy by one level.
test('dmarc-record-validator: exact result', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await page.fill(record, 'v=DMARC1; p=reject; sp=quarantine; adkim=s; rua=mailto:dmarc@example.com');
  await expect(result).toContainText('Policy for mail that fails DMARC: reject, for subdomains quarantine.', { timeout: 15000 });
  await page.fill(record, 'v=DMARC1; p=reject; sp=quarantine; t=y; rua=mailto:dmarc@example.com');
  await page.fill(domain, 'example.com');
  await expect(result).toContainText('Publish it as a TXT record at _dmarc.example.com');
  const lines = ((await result.textContent()) ?? '').split('\n');
  expect(lines[0]).toBe('Valid DMARC record, with 2 warnings. Policy for mail that fails DMARC: quarantine, for subdomains none (test mode, instead of reject).');
  const at = lines.indexOf('What receivers are asked to do with mail that fails DMARC:');
  expect(lines.slice(at + 1, at + 9)).toEqual([
    'this domain = quarantine: treat as suspicious, for example put in the spam folder [p=reject]',
    'subdomains = none: no action asked for, only monitoring [sp=quarantine]',
    'subdomains that do not exist = none: no action asked for, only monitoring [sp=quarantine]',
    '',
    'Tags (68 characters in total):',
    'v=DMARC1: DMARC version 1',
    'p=reject: refuse the message',
    'sp=quarantine: treat as suspicious, for example put in the spam folder',
  ]);
  await page.fill(record, '');
  await expect(result).toHaveText('');
});

// RFC 9990, section 4: the name of the record that authorizes reports to another domain.
test('dmarc-record-validator: deep link and external reports', async ({ page }) => {
  await page.goto(`${url}?${new URLSearchParams({ record: 'v=DMARC1; p=none; rua=mailto:reports@red.example.net', domain: 'blue.example.com' })}`);
  const result = page.locator(out);
  await expect(result).toContainText('Valid DMARC record', { timeout: 15000 });
  await expect(result).toContainText('TXT record at blue.example.com._report._dmarc.red.example.net with the value v=DMARC1;');
});

test('dmarc-record-validator: the example link works', async ({ page }) => {
  await page.goto(url);
  const link = (await page.locator('.tool-cli-code').filter({ hasText: /\/tools\/.*\?/ }).textContent()) ?? '';
  await page.goto(link.trim().slice(link.trim().indexOf('/tools/')));
  await expect(page.locator(out)).toContainText('Valid DMARC record', { timeout: 15000 });
});

test('dmarc-record-validator: example chips replace each other', async ({ page }) => {
  await page.goto(url);
  for (const [name, texts] of [
    ['Valid record', ['Valid DMARC record. Policy for mail that fails DMARC: quarantine, for subdomains reject.', '_dmarc.example.com']],
    ['Reports to another domain', ['10,485,760 bytes', 'example.com._report._dmarc.reports.example.net']],
    ['Old pct rollout', ['newer receivers ignore pct=25']],
    ['Common mistakes', ['Not valid: 4 errors', 'Did you mean p=quarantine?', 'Write pct=50.', 'Write mailto:dmarc@example.com', 'a colon, not a comma', 'do not apply DMARC at all']],
    ['Line from a zone file', ['Valid DMARC record', 'p=none only monitors', 'Publish it as a TXT record at _dmarc.example.com']],
  ] as [string, string[]][]) {
    await page.getByRole('button', { name, exact: true }).click();
    for (const text of texts) {
      await expect(async () => {
        expect(((await page.locator(out).textContent()) ?? '').replaceAll('`', '')).toContain(text);
      }).toPass({ timeout: 15000 });
    }
  }
});

test('dmarc-record-validator: two readings are refused or named', async ({ page }) => {
  await page.goto(url);
  for (const [value, text] of [
    ['v=DMARC1; p=none\nrua=mailto:a@example.com', 'line break stands for a space'],
    ['v=DMARC1; p=none;\nrua=mailto:a@example.com', 'read as a space'],
    ['v=DMARC1; p=none\nv=DMARC1; p=reject', 'There are 2 DMARC records here'],
    ['"v=DMARC1; p=none; "\n"rua=mailto:a@example.com"', 'could be the second part'],
    ['"v=DMARC1; p=none" "rua=mailto:a@example.com"', 'become one tag'],
    ['v=DMARC1\\; p=reject', 'read as a plain semicolon'],
    ['_dmarc.example.com. IN TXT v=DMARC1; p=reject', 'would be a comment'],
    ['example.com. IN TXT "v=DMARC1; p=reject"', 'with the underscore'],
    ['v=DMARC1; p=reject; pct=0.5', 'write pct=50'],
    ['v=DMARC1; p=reject; rua=mailto:a@example.com!10', 'counts bytes'],
    ['v=dmarc1; p=reject', 'case-sensitive'],
    ['v=DMARC1;\u00a0p=reject', 'a no-break space (U+00A0)'],
    ['example.com', 'does not query DNS'],
    ['v=spf1 -all', 'This is an SPF record'],
  ]) {
    await page.fill(record, value);
    await expect(page.locator(out)).toContainText(text, { timeout: 15000 });
  }
});

test('dmarc-record-validator: size limit', async ({ page }) => {
  await page.goto(url);
  const result = page.locator(out);
  await fillLarge(page, record, `v=DMARC1; p=none${'; a=1'.repeat(1996)}`);
  await expect(result).toContainText('more tags were checked but are not listed', { timeout: 15000 });
  await fillLarge(page, record, 'é'.repeat(10001));
  await expect(result).toContainText('has 10001 characters; at most 10000', { timeout: 15000 });
});
